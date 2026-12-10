use crate::util::lock;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const ORIGIN: &str = "http://127.0.0.1:4317";

#[derive(Clone, Debug, Default)]
pub struct SpawnSpec {
    pub file: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
}

pub struct Core {
    child: Child,
    pub pid: u32,
    pub port: u16,
    pub token: String,
}

fn base_env() -> Vec<(String, String)> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    env.insert("TERM".into(), "xterm-256color".into());
    env.insert("COLORTERM".into(), "truecolor".into());
    env.into_iter().collect()
}

fn resolved(rid: &str, id: &str, msg: &Value) -> Value {
    let get = |k: &str| msg.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let args: Vec<Value> = msg.get("args").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut env: HashMap<String, String> = base_env().into_iter().collect();
    if let Some(extra) = msg.get("env").and_then(Value::as_object) {
        for (k, v) in extra {
            if let Some(s) = v.as_str() {
                env.insert(k.clone(), s.to_owned());
            }
        }
    }
    json!({ "t": "resolved", "rid": rid, "ok": true, "id": id, "file": get("file"), "args": args, "env": env, "cwd": get("cwd") })
}

impl Core {
    pub fn start(exe: &Path, log: &Path) -> std::io::Result<Core> {
        let token = format!("s1{:x}", std::process::id() as u64 * 7919 + 17);
        let errlog = std::fs::File::create(log)?;
        let mut child = Command::new(exe).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(errlog).spawn()?;
        let pid = child.id();
        let stdin = Arc::new(Mutex::new(child.stdin.take().ok_or_else(|| std::io::Error::other("stdin"))?));
        let stdout = child.stdout.take().ok_or_else(|| std::io::Error::other("stdout"))?;
        write_line(&stdin, &json!({ "t": "init", "token": token, "origins": [ORIGIN], "appVersion": "s1-spike" }));
        let (port_tx, port_rx) = mpsc::channel::<u16>();
        let counter = Arc::new(AtomicU64::new(1));
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                match v.get("t").and_then(Value::as_str) {
                    Some("listening") => {
                        let _ = port_tx.send(v.get("port").and_then(Value::as_u64).unwrap_or(0) as u16);
                    }
                    Some("resolve") => {
                        let rid = v.get("rid").and_then(Value::as_str).unwrap_or("").to_owned();
                        let id = format!("s1-{}", counter.fetch_add(1, Ordering::Relaxed));
                        let msg = v.get("msg").cloned().unwrap_or(Value::Null);
                        write_line(&stdin, &resolved(&rid, &id, &msg));
                    }
                    _ => {}
                }
            }
        });
        let port = port_rx.recv_timeout(Duration::from_secs(10)).map_err(|_| std::io::Error::other("core did not report a port"))?;
        Ok(Core { child, pid, port, token })
    }

    pub fn default_exe() -> PathBuf {
        if let Ok(p) = std::env::var("S1_CORE") {
            return PathBuf::from(p);
        }
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../apps/core/target");
        let release = root.join("release/orrery-core.exe");
        if release.exists() { release } else { root.join("debug/orrery-core.exe") }
    }
}

fn write_line(stdin: &Arc<Mutex<ChildStdin>>, v: &Value) {
    let mut s = v.to_string();
    s.push('\n');
    let mut g = lock(stdin);
    let _ = g.write_all(s.as_bytes()).and_then(|_| g.flush());
}

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
