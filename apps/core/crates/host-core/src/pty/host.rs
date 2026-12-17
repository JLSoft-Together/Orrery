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

mod res;
pub use res::*;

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
    data: Option<PathBuf>,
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

    fn fresh_panes(&self) -> Panes {
        Panes { data: self.log.parent().map(Path::to_path_buf), ..Panes::default() }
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
        *lock(&self.panes) = self.fresh_panes();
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
