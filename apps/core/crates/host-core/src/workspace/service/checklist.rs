use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use core_vm::workspace::WsAction;
use serde_json::{json, Value};

use super::acts::Acts;
use super::io::ServiceIo;
use crate::sync::lock;

pub const CHANNEL: &str = "ccm:checklist";
pub const INTEGRATION_KEY: &str = "ccm.shellIntegration";
pub const WAIT_MAX: Duration = Duration::from_secs(1800);
pub const POLL: Duration = Duration::from_millis(250);

pub type Live = Arc<Mutex<HashSet<String>>>;

fn fail(e: &str) -> Value {
    json!({ "ok": false, "error": e })
}

fn list(io: &dyn ServiceIo, dir: &str, wt: &str) -> Option<Value> {
    let reply = io.desk(CHANNEL, json!([{ "dir": dir, "wt": wt, "op": "list" }]), None)?;
    (reply.get("ok") == Some(&json!(true))).then_some(reply)
}

fn report(io: &dyn ServiceIo, dir: &str, wt: &str, state: &str, head: &str) {
    let _ = io.desk(CHANNEL, json!([{ "dir": dir, "wt": wt, "op": "setCheck", "state": state, "head": head }]), None);
}

pub fn run(a: &mut Acts, live: &Live, io: Arc<dyn ServiceIo>, args: &Value) -> Value {
    let dir = args.get("dir").and_then(Value::as_str).unwrap_or("").to_owned();
    let wt = args.get("wt").and_then(Value::as_str).unwrap_or("").to_owned();
    if dir.is_empty() || wt.is_empty() {
        return fail("unavailable");
    }
    if lock(live).contains(&dir) {
        return fail("running");
    }
    if a.io.pref(INTEGRATION_KEY).as_deref() == Some("0") {
        return fail("integration");
    }
    let Some(reply) = list(a.io, &dir, &wt) else { return fail("unavailable") };
    let script = reply["check"]["script"].as_str().unwrap_or("").to_owned();
    if script.trim().is_empty() {
        return fail("script");
    }
    if !lock(live).insert(dir.clone()) {
        return fail("running");
    }
    let head = reply["head"].as_str().unwrap_or("").to_owned();
    if head.is_empty() {
        lock(live).remove(&dir);
        return json!({ "ok": true, "started": true });
    }
    report(a.io, &dir, &wt, "running", &head);
    let key = match a.m.dispatch(a.io, WsAction::RunScript { dir: Some(wt.clone()), run: script, split: None, type_only: false }).out {
        core_vm::workspace::WsOut::Key(k) => k,
        _ => {
            report(a.io, &dir, &wt, "idle", &head);
            lock(live).remove(&dir);
            return json!({ "ok": true, "started": true });
        }
    };
    let live = live.clone();
    let spawned = std::thread::Builder::new().name("ws-check".into()).spawn(move || {
        let start = std::time::Instant::now();
        let state = loop {
            if let Some(exit) = io.shell_exit(&key) {
                break if exit.code == 0 { "pass" } else { "fail" };
            }
            if start.elapsed() >= WAIT_MAX {
                break "idle";
            }
            std::thread::sleep(POLL);
        };
        report(io.as_ref(), &dir, &wt, state, &head);
        lock(&live).remove(&dir);
    });
    if spawned.is_err() {
        return fail("unavailable");
    }
    json!({ "ok": true, "started": true })
}
