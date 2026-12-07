use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::status::{env_for, status_of, Bins, Status};
use super::store::{self, Entry, Store};
use super::{provision, remove, Provider};
use crate::claude::proc::kill_tree;

pub const EVENT_LOGIN: &str = "ccm:accounts-login";
pub const EVENT_CHANGED: &str = "ccm:accounts-changed";
const OUTPUT_KEEP: usize = 16 * 1024;
const LISTENER_MARK: &str = "local listener";
const SLICE: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub poll: Duration,
    pub deadline: Duration,
    pub status_timeout: Duration,
    pub backfill_deadline: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing { poll: Duration::from_secs(2), deadline: Duration::from_secs(300), status_timeout: Duration::from_secs(5), backfill_deadline: Duration::from_secs(180) }
    }
}

pub type Emit = Arc<dyn Fn(&str, Value) + Send + Sync>;

#[derive(Clone)]
pub struct Deps {
    pub store: Store,
    pub bins: Bins,
    pub emit: Emit,
    pub timing: Timing,
    pub backfill: bool,
    pub shared_root: Arc<dyn Fn(Provider) -> PathBuf + Send + Sync>,
    pub system_email: Arc<dyn Fn(Provider) -> Option<String> + Send + Sync>,
    pub invalidate: Arc<dyn Fn(Provider) + Send + Sync>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    Busy,
    Unknown,
    NoBinary,
    Io,
}

impl StartError {
    pub fn code(self) -> &'static str {
        match self {
            StartError::Busy => "busy",
            StartError::Unknown => "unknown",
            StartError::NoBinary => "nobinary",
            StartError::Io => "io",
        }
    }
}

struct Job {
    id: String,
    cancel: Arc<AtomicBool>,
}

enum Outcome {
    Done(Status),
    Failed(&'static str),
    Cancelled,
}

#[derive(Clone)]
pub struct Login {
    deps: Arc<Deps>,
    jobs: Arc<Mutex<HashMap<Provider, Job>>>,
}

fn keep_tail(buf: &Mutex<String>, chunk: &str) {
    let Ok(mut b) = buf.lock() else { return };
    b.push_str(chunk);
    if b.len() > OUTPUT_KEEP * 2 {
        let mut cut = b.len() - OUTPUT_KEEP;
        while !b.is_char_boundary(cut) {
            cut += 1;
        }
        b.drain(..cut);
    }
}

fn drain(mut r: impl Read + Send + 'static, buf: Arc<Mutex<String>>) {
    std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(n) = r.read(&mut chunk) {
            if n == 0 {
                break;
            }
            keep_tail(&buf, &String::from_utf8_lossy(&chunk[..n]));
        }
    });
}

fn base_command(bin: &str, args: &[&str], provider: Provider, home: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.args(args).env_clear().envs(env_for(provider, Some(home)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd
}

fn spawn_login(deps: &Deps, provider: Provider, home: &Path) -> std::io::Result<(Child, Arc<Mutex<String>>)> {
    let args: &[&str] = match provider {
        Provider::Claude => &["auth", "login", "--claudeai"],
        Provider::Codex => &["login"],
    };
    let mut cmd = base_command(deps.bins.program(provider), args, provider, home);
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let out = Arc::new(Mutex::new(String::new()));
    if let Some(o) = child.stdout.take() {
        drain(o, out.clone());
    }
    if let Some(e) = child.stderr.take() {
        drain(e, out.clone());
    }
    Ok((child, out))
}

fn norm_email(s: &str) -> String {
    s.trim().to_lowercase()
}

fn upsert(store: &Store, provider: Provider, id: &str, email: &str, plan: Option<&str>, now_ms: f64) -> std::io::Result<()> {
    store.update(|a| {
        let g = a.group_mut(provider);
        match g.list.iter_mut().find(|e| e.id == id) {
            Some(e) => {
                e.email = email.to_string();
                e.plan = plan.map(str::to_string);
            }
            None => g.list.push(Entry { id: id.to_string(), email: email.to_string(), added_at: now_ms, plan: plan.map(str::to_string), extra: Map::new() }),
        }
        ((), true)
    })
}

fn duplicate_of(deps: &Deps, provider: Provider, id: &str, email: &str) -> bool {
    if email.is_empty() {
        return false;
    }
    let key = norm_email(email);
    let a = deps.store.load().accounts;
    if a.group(provider).list.iter().any(|e| e.id != id && norm_email(&e.email) == key) {
        return true;
    }
    (deps.system_email)(provider).is_some_and(|s| norm_email(&s) == key)
}

fn codex_backfill(deps: &Deps, home: &Path) {
    let Ok((mut child, _out)) = spawn_idle(deps, home) else { return };
    let started = Instant::now();
    let db = home.join("state_5.sqlite");
    while started.elapsed() < deps.timing.backfill_deadline {
        std::thread::sleep(Duration::from_secs(3).min(deps.timing.backfill_deadline));
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        if backfill_complete(&db) {
            break;
        }
    }
    kill_tree(&mut child);
    let _ = child.wait();
}

fn spawn_idle(deps: &Deps, home: &Path) -> std::io::Result<(Child, Arc<Mutex<String>>)> {
    let mut cmd = base_command(deps.bins.program(Provider::Codex), &["app-server"], Provider::Codex, home);
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let out = Arc::new(Mutex::new(String::new()));
    if let Some(o) = child.stdout.take() {
        drain(o, out.clone());
    }
    if let Some(e) = child.stderr.take() {
        drain(e, out.clone());
    }
    Ok((child, out))
}

fn backfill_complete(db: &Path) -> bool {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let Ok(conn) = rusqlite::Connection::open_with_flags(db, flags) else { return false };
    conn.query_row("SELECT status FROM backfill_state WHERE id = 1", [], |r| r.get::<_, String>(0)).is_ok_and(|s| s == "complete")
}

impl Login {
    pub fn new(deps: Deps) -> Self {
        Login { deps: Arc::new(deps), jobs: Arc::new(Mutex::new(HashMap::new())) }
    }

    pub fn active(&self, provider: Provider) -> Option<String> {
        self.jobs.lock().ok()?.get(&provider).map(|j| j.id.clone())
    }

    pub fn start(&self, provider: Provider, existing: Option<&str>) -> Result<String, StartError> {
        let deps = &self.deps;
        let mut jobs = self.jobs.lock().map_err(|_| StartError::Io)?;
        if jobs.contains_key(&provider) {
            return Err(StartError::Busy);
        }
        let (id, home, fresh) = match existing {
            Some(id) => {
                let known = deps.store.load().accounts.group(provider).has(id);
                let home = deps.store.home_of(provider, id).filter(|h| known && h.is_dir()).ok_or(StartError::Unknown)?;
                (id.to_string(), home, false)
            }
            None => {
                let loaded = deps.store.load().accounts;
                let mut id = store::new_id();
                while loaded.group(provider).has(&id) || deps.store.home_of(provider, &id).is_some_and(|h| h.exists()) {
                    id = store::new_id();
                }
                let home = deps.store.home_of(provider, &id).ok_or(StartError::Io)?;
                (id, home, true)
            }
        };
        let account_dir = home.parent().map(Path::to_path_buf).ok_or(StartError::Io)?;
        if fresh && provision::prepare(provider, &(deps.shared_root)(provider), &home).is_err() {
            remove::remove_account(&account_dir);
            return Err(StartError::Io);
        }
        let (child, out) = match spawn_login(deps, provider, &home) {
            Ok(v) => v,
            Err(e) => {
                if fresh {
                    remove::remove_account(&account_dir);
                }
                return Err(if e.kind() == std::io::ErrorKind::NotFound { StartError::NoBinary } else { StartError::Io });
            }
        };
        let cancel = Arc::new(AtomicBool::new(false));
        jobs.insert(provider, Job { id: id.clone(), cancel: cancel.clone() });
        drop(jobs);
        self.emit_login(provider, &id, "waiting", None);
        let me = self.clone();
        let job_id = id.clone();
        std::thread::spawn(move || me.run_job(provider, &job_id, &home, &account_dir, fresh, child, &out, &cancel));
        Ok(id)
    }

    pub fn shutdown(&self, wait: Duration) -> bool {
        let Ok(jobs) = self.jobs.lock() else { return false };
        for j in jobs.values() {
            j.cancel.store(true, Ordering::SeqCst);
        }
        drop(jobs);
        let started = Instant::now();
        loop {
            if self.jobs.lock().map(|j| j.is_empty()).unwrap_or(true) {
                return true;
            }
            if started.elapsed() >= wait {
                return false;
            }
            std::thread::sleep(SLICE);
        }
    }

    pub fn cancel(&self, provider: Provider, id: &str) -> bool {
        let Ok(jobs) = self.jobs.lock() else { return false };
        match jobs.get(&provider) {
            Some(j) if j.id == id => {
                j.cancel.store(true, Ordering::SeqCst);
                true
            }
            _ => false,
        }
    }

    fn emit_login(&self, provider: Provider, id: &str, state: &str, reason: Option<&str>) {
        let mut v = json!({"provider": provider.as_str(), "id": id, "state": state});
        if let (Some(r), Some(o)) = (reason, v.as_object_mut()) {
            o.insert("reason".into(), json!(r));
        }
        (self.deps.emit)(EVENT_LOGIN, v);
    }

    fn poll_status(&self, provider: Provider, home: &Path) -> Option<Status> {
        status_of(&self.deps.bins, provider, Some(home), self.deps.timing.status_timeout).ok().filter(|s| s.logged_in)
    }

    fn wait_outcome(&self, provider: Provider, home: &Path, fresh: bool, child: &mut Child, out: &Mutex<String>, cancel: &AtomicBool) -> Outcome {
        let t = self.deps.timing;
        let started = Instant::now();
        let mut next_poll = Instant::now() + t.poll;
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Outcome::Cancelled;
            }
            if let Ok(Some(exit)) = child.try_wait() {
                if let Some(s) = self.poll_status(provider, home).filter(|_| fresh || exit.success()) {
                    return Outcome::Done(s);
                }
                let listener = out.lock().is_ok_and(|o| o.contains(LISTENER_MARK));
                return Outcome::Failed(if listener { "listener" } else { "exit" });
            }
            if started.elapsed() >= t.deadline {
                return Outcome::Failed("timeout");
            }
            if fresh && Instant::now() >= next_poll {
                if let Some(s) = self.poll_status(provider, home) {
                    return Outcome::Done(s);
                }
                next_poll = Instant::now() + t.poll;
            }
            std::thread::sleep(SLICE);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run_job(&self, provider: Provider, id: &str, home: &Path, account_dir: &Path, fresh: bool, mut child: Child, out: &Mutex<String>, cancel: &AtomicBool) {
        let outcome = self.wait_outcome(provider, home, fresh, &mut child, out, cancel);
        kill_tree(&mut child);
        let _ = child.wait();
        (self.deps.invalidate)(provider);
        let (state, reason): (&str, Option<String>) = match outcome {
            Outcome::Done(s) => self.finish(provider, id, home, account_dir, fresh, &s),
            Outcome::Failed(r) => {
                if fresh {
                    remove::remove_account(account_dir);
                }
                ("failed", Some(r.to_string()))
            }
            Outcome::Cancelled => {
                if fresh {
                    remove::remove_account(account_dir);
                }
                ("cancelled", None)
            }
        };
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.remove(&provider);
        }
        self.emit_login(provider, id, state, reason.as_deref());
        if state == "done" {
            (self.deps.emit)(EVENT_CHANGED, json!({}));
        }
    }

    fn finish(&self, provider: Provider, id: &str, home: &Path, account_dir: &Path, fresh: bool, s: &Status) -> (&'static str, Option<String>) {
        let email = s.email.clone().unwrap_or_default();
        if duplicate_of(&self.deps, provider, id, &email) {
            if fresh {
                remove::remove_account(account_dir);
            }
            return ("duplicate", Some(email));
        }
        let now = crate::util::now_ms();
        if upsert(&self.deps.store, provider, id, &email, s.plan.as_deref(), now).is_err() {
            if fresh {
                remove::remove_account(account_dir);
            }
            return ("failed", Some("store".to_string()));
        }
        if provider == Provider::Codex && fresh && self.deps.backfill {
            let deps = self.deps.clone();
            let home = home.to_path_buf();
            std::thread::spawn(move || codex_backfill(&deps, &home));
        }
        ("done", None)
    }
}
