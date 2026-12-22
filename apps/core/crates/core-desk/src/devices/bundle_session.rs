use super::adb::{fail, Adb};
use super::install::classify_install;
use super::parse::err;
use crate::run::proc::kill_pid_only;
use serde_json::Value;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

pub const ABANDON_MS: u64 = 20_000;
pub const CREATE_MS: u64 = 60_000;

#[derive(Debug, Clone, Copy)]
pub struct Pace {
    pub base_ms: u64,
    pub max_ms: u64,
}

impl Pace {
    pub fn for_bytes(&self, bytes: u64) -> u64 {
        self.base_ms.saturating_add(bytes / 1024).min(self.max_ms)
    }
}

fn succeeded(out: &str) -> bool {
    out.lines().any(|l| l.trim().starts_with("Success"))
}

fn refused(out: &str) -> Value {
    if out.contains("INSTALL_FAILED_MISSING_SPLIT") {
        return fail("no-split", out);
    }
    fail(classify_install(out).unwrap_or("other"), out)
}

pub fn session_id(out: &str) -> Option<u64> {
    let tail = out.split_once("Success: created install session [")?.1;
    tail.split_once(']')?.0.parse().ok()
}

fn pm(adb: &Adb, id: &str, args: &[&str], ms: u64) -> Result<String, Value> {
    let args: Vec<String> = std::iter::once("pm").chain(args.iter().copied()).map(str::to_string).collect();
    match adb.shell(id, &args, Some(ms)) {
        None => Err(err("adb-missing")),
        Some(r) if r.timed_out => Err(err("timeout")),
        Some(r) => Ok(r.out),
    }
}

fn drain(mut source: impl Read + Send + 'static, done: mpsc::Sender<Vec<u8>>) {
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = (&mut source).take(64 * 1024).read_to_end(&mut out);
        let _ = done.send(out);
    });
}

fn write(adb: &Adb, id: &str, session: u64, apk: &PathBuf, pace: Pace) -> Result<(), Value> {
    let mut file = File::open(apk).map_err(|_| err("other"))?;
    let size = file.metadata().map_err(|_| err("other"))?.len();
    let name = apk.file_name().and_then(|n| n.to_str()).ok_or_else(|| err("other"))?;
    let args: Vec<String> = ["shell", "pm", "install-write", "-S", &size.to_string(), &session.to_string(), name, "-"].iter().map(|s| s.to_string()).collect();
    let Some(mut child) = adb.spawn_adb(id, &args, true) else { return Err(err("adb-missing")) };
    let pid = child.id();
    let (Some(mut stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
        kill_pid_only(pid);
        return Err(err("adb-missing"));
    };
    let (out_tx, out_rx) = mpsc::channel();
    drain(stdout, out_tx.clone());
    drain(stderr, out_tx);
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut file, &mut stdin);
    });
    let (end_tx, end_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = end_tx.send(child.wait().is_ok());
    });
    if end_rx.recv_timeout(Duration::from_millis(pace.for_bytes(size))).is_err() {
        kill_pid_only(pid);
        return Err(err("timeout"));
    }
    let mut out = String::new();
    for _ in 0..2 {
        if let Ok(bytes) = out_rx.recv_timeout(Duration::from_millis(1500)) {
            out.push_str(&String::from_utf8_lossy(&bytes));
            out.push('\n');
        }
    }
    if succeeded(&out) { Ok(()) } else { Err(refused(&out)) }
}

pub fn install(adb: &Adb, id: &str, apks: &[PathBuf], pace: Pace, alive: &dyn Fn()) -> Result<(), Value> {
    let total: u64 = apks.iter().filter_map(|p| p.metadata().ok()).map(|m| m.len()).sum();
    let out = pm(adb, id, &["install-create", "-r", "-t", "-S", &total.to_string()], CREATE_MS.min(pace.max_ms))?;
    let Some(session) = session_id(&out) else { return Err(refused(&out)) };
    let result = (|| {
        for apk in apks {
            alive();
            write(adb, id, session, apk, pace)?;
        }
        alive();
        let out = pm(adb, id, &["install-commit", &session.to_string()], pace.for_bytes(total))?;
        if succeeded(&out) { Ok(()) } else { Err(refused(&out)) }
    })();
    if result.is_err() {
        let _ = pm(adb, id, &["install-abandon", &session.to_string()], ABANDON_MS);
    }
    result
}
