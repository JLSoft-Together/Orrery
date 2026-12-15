use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use core_desk::accounts::{accounts_dir, data_dir_from_env, prepare::prepare_for_spawn, Provider};

use super::account_env;
use super::branch::Branches;
use crate::agent_env::presets::{child_env, is_session_id, preset_command_with, resolve_cwd, AgentOpts, PRESETS};
use crate::agent_env::shell_init::write_bash_init;
use crate::agent_env::shim::{apply_accounts_env, apply_loopback_no_proxy, apply_pane_shim_env, init_dir_for, shim_dir_for, write_shims, write_zsh_init};
use crate::config::{random_hex, uuid};
use crate::core::HostCore;
use crate::mcp::McpLink;
use crate::worktree::{self, PaneDir};

pub const PROTOCOL_PREFIX: &str = "ccm.pty.";
pub const NATIVE_ORIGIN: &str = "orrery-native://app";
pub const REMOTE_ORIGIN: &str = "orrery-remote://gateway";
const START_TIMEOUT: Duration = Duration::from_secs(10);
const STOP_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_LIVE: usize = 16;
const CORE_ENV_KEYS: [&str; 11] = ["PATH", "SYSTEMROOT", "WINDIR", "COMSPEC", "TEMP", "TMP", "TMPDIR", "HOME", "USERPROFILE", "LANG", "LC_ALL"];

#[derive(Clone)]
pub struct Endpoint {
    pub url: String,
    pub protocol: String,
}

struct Host {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    endpoint: Endpoint,
}

#[derive(Default)]
struct Panes {
    live: HashMap<String, bool>,
    dirs: HashMap<String, PaneDir>,
    census: Vec<mpsc::Sender<Vec<Value>>>,
}

impl Panes {
    fn dirs(&self) -> Vec<PaneDir> {
        self.dirs.values().cloned().collect()
    }
}

pub struct PtyHost {
    core: Weak<HostCore>,
    bin: PathBuf,
    origins: Vec<String>,
    version: String,
    log: PathBuf,
    host: Mutex<Option<Host>>,
    stopped: Mutex<bool>,
    panes: Arc<Mutex<Panes>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn send(stdin: &Mutex<ChildStdin>, msg: &Value) {
    let mut line = msg.to_string();
    line.push('\n');
    let mut s = lock(stdin);
    let _ = s.write_all(line.as_bytes());
    let _ = s.flush();
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(std::env::temp_dir, PathBuf::from)
}

type Prepare<'a> = &'a dyn Fn(Provider, &str) -> std::io::Result<Option<PathBuf>>;

pub fn resolve(rid: &str, msg: &Value, live: usize, home: &Path, mcp: Option<&McpLink>) -> (Value, Option<String>) {
    let dir = mcp.and_then(|m| m.config.as_deref()).and_then(Path::parent).map_or_else(|| accounts_dir(&data_dir_from_env()), |p| p.join("accounts"));
    resolve_with(rid, msg, live, home, mcp, &dir, &|p, id| prepare_for_spawn(&dir, p, id))
}

pub fn resolve_with(rid: &str, msg: &Value, live: usize, home: &Path, mcp: Option<&McpLink>, accounts: &Path, prepare: Prepare) -> (Value, Option<String>) {
    let fail = |m: &str| (json!({ "t": "resolved", "rid": rid, "ok": false, "message": m }), None);
    let preset = msg.get("preset").and_then(Value::as_str).unwrap_or("");
    if !PRESETS.contains(&preset) {
        return fail("preset");
    }
    let Some(cwd) = resolve_cwd(msg.get("cwd").and_then(Value::as_str), home) else { return fail("cwd") };
    if live >= MAX_LIVE {
        return fail("limit");
    }
    let resume = msg.get("resume").and_then(Value::as_str);
    if msg.get("resume").is_some() && (preset == "shell" || !resume.is_some_and(is_session_id)) {
        return fail("preset");
    }
    let fork = msg.get("fork").and_then(Value::as_bool) == Some(true);
    if fork && (resume.is_none() || !matches!(preset, "claude" | "codex")) {
        return fail("preset");
    }
    let wanted = msg.get("account").and_then(Value::as_str).filter(|a| !a.is_empty() && *a != "system");
    let provider = Provider::parse(preset).filter(|_| wanted.is_some());
    let mut account_home: Option<PathBuf> = None;
    let mut account_missing = false;
    if let (Some(provider), Some(id)) = (provider, wanted) {
        match prepare(provider, id) {
            Ok(Some(h)) => account_home = Some(h),
            Ok(None) => account_missing = true,
            Err(_) => return fail("account"),
        }
    }
    let minted = (preset == "claude" && (resume.is_none() || fork) && msg.get("open").is_none()).then(|| msg.get("session").and_then(Value::as_str)).flatten().filter(|s| is_session_id(s));
    let open = msg.get("open").and_then(Value::as_str);
    let ticket = open.and_then(|o| mcp.and_then(|m| m.reg.take_ticket(o, preset)));
    let (ticket_session, ticket_name) = ticket.clone().unwrap_or((None, None));
    let session = ticket_session.as_deref().or(minted);
    let config = mcp.and_then(|m| m.config.as_deref()).filter(|f| f.is_file() || crate::mcp::write_config(f));
    let want_shim = msg.get("shim").and_then(Value::as_bool) == Some(true);
    let shim_dir = config.filter(|_| want_shim).and_then(shim_dir_for).filter(|d| write_shims(d, cfg!(windows)));
    let nonce = (preset == "shell" && msg.get("integrate").and_then(Value::as_bool) == Some(true)).then(|| random_hex(16));
    let zsh_init = config.filter(|_| (shim_dir.is_some() || nonce.is_some()) && !cfg!(windows)).and_then(init_dir_for).filter(|d| write_zsh_init(d) && (nonce.is_none() || write_bash_init(d)));
    let launch = msg.get("launch");
    let launch_str = |k: &str| launch.and_then(|l| l.get(k)).and_then(Value::as_str).map(str::to_owned);
    let opts = AgentOpts {
        mcp: config.is_some(),
        name: ticket_name.or_else(|| msg.get("name").and_then(Value::as_str).map(str::to_owned)),
        shim: shim_dir.is_some(),
        zsh_init: zsh_init.map(|d| d.to_string_lossy().into_owned()),
        nonce: nonce.clone(),
        model: launch_str("model"),
        permission: launch_str("permission"),
        effort: launch_str("effort"),
        fork,
    };
    let get = |k: &str| std::env::var(k).ok();
    let spec = preset_command_with(preset, cfg!(windows), &get, resume, session, &opts);
    let mut env: serde_json::Map<String, Value> = serde_json::Map::new();
    let base_env = match &account_home {
        Some(h) => account_env::with_account_home(preset, child_env(std::env::vars()), h),
        None => child_env(std::env::vars()),
    };
    for (k, v) in base_env.into_iter().chain(spec.env) {
        env.insert(k, Value::String(v));
    }
    if let Some(dir) = &shim_dir {
        apply_pane_shim_env(&mut env, preset, cfg!(windows), &dir.to_string_lossy());
        apply_accounts_env(&mut env, &accounts.to_string_lossy());
    }
    let id = uuid();
    let agent = if fork { session } else { resume.or(session) };
    if let Some(m) = mcp {
        let cwd_text = cwd.to_string_lossy().into_owned();
        let token = m.reg.add(&id, preset, &cwd_text, agent, open.filter(|_| ticket.is_some()));
        env.insert("ORRERY_API".into(), json!(format!("http://127.0.0.1:{}", m.port)));
        env.insert("ORRERY_TOKEN".into(), json!(token));
        if let Some(file) = config {
            env.insert("ORRERY_MCP_CONFIG".into(), json!(file.to_string_lossy()));
        }
        apply_loopback_no_proxy(&mut env, cfg!(windows));
    }
    let mut reply = json!({ "t": "resolved", "rid": rid, "ok": true, "id": id, "file": spec.file, "args": spec.args, "env": env, "cwd": cwd.to_string_lossy() });
    if let Some(agent) = agent {
        reply["agentSession"] = json!(agent);
    }
    if account_missing {
        reply["accountMissing"] = json!(true);
    }
    if let Some(n) = nonce.filter(|_| spec.integrated) {
        reply["si"] = json!(n);
    }
    (reply, Some(id))
}

pub fn live_roots(dirs: &[PaneDir]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for d in dirs.iter().filter(|d| !d.exited) {
        for dir in std::iter::once(&d.cwd).chain(d.live_cwd.as_ref()) {
            if !dir.is_empty() && !out.contains(dir) {
                out.push(dir.clone());
            }
        }
    }
    out
}

fn answer(msg: &Value, panes: &mut Panes, home: &Path, mcp: Option<&McpLink>) -> Option<Value> {
    let pane_id = msg.get("id").and_then(Value::as_str);
    let t = msg.get("t").and_then(Value::as_str)?;
    let rid = msg.get("rid").and_then(Value::as_str).unwrap_or("");
    match t {
        "resolve" => {
            let live = panes.live.values().filter(|alive| **alive).count();
            let (reply, id) = resolve(rid, msg.get("msg").unwrap_or(&Value::Null), live, home, mcp);
            if let Some(id) = id {
                let cwd = reply.get("cwd").and_then(Value::as_str).unwrap_or("").to_owned();
                panes.dirs.insert(id.clone(), PaneDir { cwd, live_cwd: None, exited: false });
                panes.live.insert(id, true);
            }
            Some(reply)
        }
        "spawned" | "pid" => {
            let pid = msg.get("pid").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
            if let (Some(id), Some(m)) = (pane_id, mcp) {
                if t == "spawned" {
                    m.reg.spawned(id, pid);
                } else {
                    m.reg.set_pid(id, pid);
                }
            }
            None
        }
        "exited" => {
            if let Some(id) = pane_id {
                panes.live.insert(id.to_owned(), false);
                if let Some(d) = panes.dirs.get_mut(id) {
                    d.exited = true;
                }
                if let Some(m) = mcp {
                    m.reg.exited(id);
                }
            }
            None
        }
        "removed" => {
            if let Some(id) = pane_id {
                panes.live.remove(id);
                panes.dirs.remove(id);
                if let Some(m) = mcp {
                    m.reg.removed(id);
                }
            }
            None
        }
        "cwd" => {
            let raw = msg.get("cwd").and_then(Value::as_str).unwrap_or("");
            let ok = (!raw.is_empty()).then(|| resolve_cwd(Some(raw), home)).flatten().filter(|p| p.parent().is_some());
            if let (Some(id), Some(p)) = (pane_id, ok.as_ref()) {
                if let Some(d) = panes.dirs.get_mut(id) {
                    d.live_cwd = Some(p.to_string_lossy().into_owned());
                }
                if let Some(m) = mcp {
                    m.reg.set_live_cwd(id, &p.to_string_lossy());
                }
            }
            Some(json!({ "t": "cwd-ok", "rid": rid, "cwd": ok.map(|p| p.to_string_lossy().into_owned()) }))
        }
        _ => None,
    }
}

fn branch_target(msg: &Value, reply: Option<&Value>, panes: &Panes) -> Option<(String, String)> {
    let id = msg.get("id").and_then(Value::as_str)?;
    let dir = match msg.get("t").and_then(Value::as_str)? {
        "spawned" => panes.dirs.get(id).filter(|d| !d.exited).map(|d| d.cwd.clone())?,
        "cwd" => reply?.get("cwd").and_then(Value::as_str)?.to_owned(),
        _ => return None,
    };
    (!dir.is_empty()).then(|| (id.to_owned(), dir))
}

pub fn app_origins(app_origin: &str) -> Vec<String> {
    vec![app_origin.to_owned(), REMOTE_ORIGIN.to_owned(), NATIVE_ORIGIN.to_owned()]
}

pub fn init_message(token: &str, origins: &[String], version: &str) -> Value {
    json!({ "t": "init", "token": token, "origins": origins, "appVersion": version })
}

impl PtyHost {
    pub fn new(core: Weak<HostCore>, bin: PathBuf, origins: Vec<String>, version: String, log: PathBuf) -> PtyHost {
        PtyHost { core, bin, origins, version, log, host: Mutex::new(None), stopped: Mutex::new(false), panes: Arc::new(Mutex::new(Panes::default())) }
    }

    pub fn pane_roots(&self) -> Vec<String> {
        live_roots(&lock(&self.panes).dirs())
    }

    pub fn endpoint(&self) -> Result<Endpoint, String> {
        if *lock(&self.stopped) {
            return Err("pty host stopped".into());
        }
        let mut host = lock(&self.host);
        if let Some(h) = host.as_mut() {
            if matches!(h.child.try_wait(), Ok(None)) {
                return Ok(h.endpoint.clone());
            }
        }
        let started = self.launch()?;
        let endpoint = started.endpoint.clone();
        *host = Some(started);
        Ok(endpoint)
    }

    fn launch(&self) -> Result<Host, String> {
        if !self.bin.is_file() {
            return Err(format!("orrery-core not found at {}", self.bin.display()));
        }
        let log = std::fs::OpenOptions::new().create(true).append(true).open(&self.log).map_err(|e| e.to_string())?;
        let mut cmd = Command::new(&self.bin);
        cmd.env_clear();
        for (k, v) in std::env::vars() {
            if CORE_ENV_KEYS.contains(&k.to_ascii_uppercase().as_str()) {
                cmd.env(k, v);
            }
        }
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(log));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("orrery-core pty: {e}"))?;
        let stdin = Arc::new(Mutex::new(child.stdin.take().ok_or("no stdin")?));
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let token = random_hex(32);
        send(&stdin, &init_message(&token, &self.origins, &self.version));
        let (tx, rx) = mpsc::channel::<u16>();
        let writer = stdin.clone();
        *lock(&self.panes) = Panes::default();
        let core = self.core.upgrade();
        if let Some(link) = core.as_ref().and_then(HostCore::mcp_link) {
            link.reg.reset();
        }
        drop(core);
        let shared = self.panes.clone();
        let weak = self.core.clone();
        let _ = std::thread::Builder::new().name("pty-control".into()).spawn(move || {
            let home = home();
            let out = writer.clone();
            let branches = Branches::new(Arc::new(move |id: &str, branch: Option<&str>| send(&out, &json!({ "t": "branch", "id": id, "branch": branch }))));
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
                if msg.get("t").and_then(Value::as_str) == Some("listening") {
                    if let Some(port) = msg.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()) {
                        let _ = tx.send(port);
                    }
                    continue;
                }
                if msg.get("t").and_then(Value::as_str) == Some("census-reply") {
                    let rows = msg.get("sessions").and_then(Value::as_array).cloned().unwrap_or_default();
                    for waiter in lock(&shared).census.drain(..) {
                        let _ = waiter.send(rows.clone());
                    }
                    continue;
                }
                if msg.get("t").and_then(Value::as_str) == Some("wt") {
                    let (rid, req, dirs, out, home) = (msg.get("rid").and_then(Value::as_str).unwrap_or("").to_owned(), msg.get("msg").cloned().unwrap_or(Value::Null), lock(&shared).dirs(), writer.clone(), home.clone());
                    let _ = std::thread::Builder::new().name("pty-worktree".into()).spawn(move || {
                        let reply = worktree::answer(&req, &dirs, &home);
                        send(&out, &json!({ "t": "wt-reply", "rid": rid, "reply": reply }));
                    });
                    continue;
                }
                let core = weak.upgrade();
                let reply = answer(&msg, &mut lock(&shared), &home, core.as_ref().and_then(HostCore::mcp_link));
                drop(core);
                if let Some(reply) = &reply {
                    send(&writer, reply);
                }
                if let Some((id, dir)) = branch_target(&msg, reply.as_ref(), &lock(&shared)) {
                    branches.track(&id, &dir);
                } else if let (Some("removed"), Some(id)) = (msg.get("t").and_then(Value::as_str), msg.get("id").and_then(Value::as_str)) {
                    branches.remove(id);
                }
            }
        });
        let deadline = Instant::now() + START_TIMEOUT;
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(port) => Ok(Host { child, stdin, endpoint: Endpoint { url: format!("ws://127.0.0.1:{port}/pty"), protocol: format!("{PROTOCOL_PREFIX}{token}") } }),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                Err("pty host did not start".into())
            }
        }
    }

    pub fn census(&self, timeout: Duration) -> Option<Vec<Value>> {
        let rx = {
            let mut host = lock(&self.host);
            let Some(h) = host.as_mut() else { return Some(Vec::new()) };
            if !matches!(h.child.try_wait(), Ok(None)) {
                return Some(Vec::new());
            }
            let (tx, rx) = mpsc::channel();
            lock(&self.panes).census.push(tx);
            send(&h.stdin, &json!({ "t": "census" }));
            rx
        };
        rx.recv_timeout(timeout).ok()
    }

    pub fn input(&self, id: &str, data: &str) -> bool {
        let mut host = lock(&self.host);
        let Some(h) = host.as_mut() else { return false };
        if !matches!(h.child.try_wait(), Ok(None)) {
            return false;
        }
        send(&h.stdin, &json!({ "t": "input", "id": id, "data": data }));
        true
    }

    pub fn stop(&self) {
        *lock(&self.stopped) = true;
        let Some(mut host) = lock(&self.host).take() else { return };
        send(&host.stdin, &json!({ "t": "shutdown" }));
        let deadline = Instant::now() + STOP_TIMEOUT;
        while Instant::now() < deadline {
            if !matches!(host.child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = host.child.kill();
        let _ = host.child.wait();
    }
}

#[cfg(test)]
mod tests;
