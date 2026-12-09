use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{mpsc, Arc, OnceLock};
use std::time::Duration;

use core_prefs::{ImportMode, ImportResult, PrefOp, Prefs};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::Shell;

pub const BATCH: Duration = Duration::from_millis(250);
pub const PANIC_DEADLINE: Duration = Duration::from_millis(200);
pub const CHANGED: &str = "ccm:prefs-changed";
pub const APPLY: &str = "ccm:prefs-apply";
pub const IMPORT: &str = "ccm:prefs-import";

static KICK: OnceLock<mpsc::Sender<()>> = OnceLock::new();
static PANIC_PREFS: OnceLock<Arc<Prefs>> = OnceLock::new();

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportArgs {
    #[serde(default)]
    entries: BTreeMap<String, String>,
    mode: String,
    #[serde(default)]
    revs: BTreeMap<String, u64>,
    #[serde(default)]
    removes: Vec<String>,
}

pub fn open(data_dir: &Path) -> Result<Arc<Prefs>, String> {
    let prefs = Prefs::open(data_dir).map_err(|e| e.to_string())?;
    if prefs.read_only() {
        eprintln!("[shell] prefs: {:?} file, read only", prefs.source());
    }
    Ok(Arc::new(prefs))
}

fn flush(prefs: &Prefs) {
    if let Err(e) = prefs.flush() {
        eprintln!("[shell] prefs flush: {e}");
    }
}

pub fn start_writer(prefs: &Arc<Prefs>) {
    let (tx, rx) = mpsc::channel::<()>();
    if KICK.set(tx).is_err() {
        return;
    }
    let worker = prefs.clone();
    let spawned = std::thread::Builder::new().name("prefs-flush".into()).spawn(move || {
        while rx.recv().is_ok() {
            std::thread::sleep(BATCH);
            while rx.try_recv().is_ok() {}
            flush(&worker);
        }
    });
    if let Err(e) = spawned {
        eprintln!("[shell] prefs writer: {e}");
    }
    if prefs.is_dirty() {
        schedule();
    }
}

pub fn schedule() {
    if let Some(tx) = KICK.get() {
        let _ = tx.send(());
    }
}

pub fn local_snapshot(prefs: &Prefs) -> Option<Value> {
    let snap = prefs.snapshot();
    (!snap.values.is_empty() || prefs.mode() == core_prefs::BootMode::Serve).then(|| json!(snap.values))
}

fn log_rejected(prefs: &Prefs) {
    for (key, why) in prefs.take_rejected() {
        eprintln!("[shell] prefs rejected {key}: {why:?}");
    }
}

fn changed(prefs: &Prefs, revs: &BTreeMap<String, u64>, rev: u64) -> Option<Value> {
    let keys: Vec<&String> = revs.iter().filter(|(_, r)| **r == rev).map(|(k, _)| k).collect();
    if keys.is_empty() {
        return None;
    }
    let values: BTreeMap<&String, Option<String>> = keys.iter().map(|k| (*k, prefs.get(k))).collect();
    let revs: BTreeMap<&String, u64> = keys.iter().map(|k| (*k, rev)).collect();
    Some(json!({ "keys": keys, "revs": revs, "values": values }))
}

pub fn apply(prefs: &Prefs, raw: &Value) -> Result<(Value, Option<Value>), String> {
    let ops: Vec<PrefOp> = serde_json::from_value(raw.clone()).map_err(|e| format!("prefs ops: {e}"))?;
    let before = prefs.rev();
    let done = prefs.apply(&ops).map_err(|e| e.to_string())?;
    log_rejected(prefs);
    let event = (done.rev != before).then(|| changed(prefs, &done.revs, done.rev)).flatten();
    Ok((json!(done), event))
}

pub fn import(prefs: &Prefs, raw: &Value) -> Result<(Value, Option<Value>), String> {
    let args: ImportArgs = serde_json::from_value(raw.clone()).map_err(|e| format!("prefs import: {e}"))?;
    let before = prefs.rev();
    let done: ImportResult = match args.mode.as_str() {
        "first" => prefs.import(args.entries, ImportMode::First),
        "merge" => prefs.import(args.entries, ImportMode::Merge { newer: false }),
        "newer" => prefs.merge_newer(args.entries, args.removes, args.revs),
        other => return Err(format!("prefs import mode {other}")),
    }
    .map_err(|e| e.to_string())?;
    log_rejected(prefs);
    let rev = prefs.rev();
    let event = (rev != before).then(|| changed(prefs, &done.revs, rev)).flatten();
    Ok((json!(done), event))
}

pub fn handles(channel: &str) -> bool {
    channel == APPLY || channel == IMPORT
}

pub fn dispatch(app: &AppHandle, _label: &str, channel: &str, args: &[Value]) -> Result<Value, String> {
    let shell = app.state::<Shell>();
    let arg = args.first().unwrap_or(&Value::Null);
    let (reply, event) = if channel == APPLY { apply(&shell.prefs, arg)? } else { import(&shell.prefs, arg)? };
    if let Some(payload) = event {
        schedule();
        let _ = app.emit(CHANGED, payload);
    }
    Ok(reply)
}

pub fn install_panic_hook(prefs: Arc<Prefs>) {
    if PANIC_PREFS.set(prefs).is_err() {
        return;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(p) = PANIC_PREFS.get() {
            if let Err(e) = p.flush_on_panic(PANIC_DEADLINE) {
                eprintln!("[shell] prefs flush on panic: {e}");
            }
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = crate::config::test_temp_dir().join(format!("shell-prefs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn page_ops_parse_and_only_changed_keys_are_broadcast() {
        let d = dir("apply");
        let prefs = open(&d).unwrap();
        let (reply, event) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.a", "value": "1" }, { "op": "set", "key": "ccm.token", "value": "x" }])).unwrap();
        assert_eq!(reply["rejected"], json!(["ccm.token"]));
        assert_eq!(event.unwrap(), json!({ "keys": ["ccm.a"], "revs": { "ccm.a": 1 }, "values": { "ccm.a": "1" } }));
        let (_, same) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.a", "value": "1" }])).unwrap();
        assert!(same.is_none());
        let (_, gone) = apply(&prefs, &json!([{ "op": "remove", "key": "ccm.a" }])).unwrap();
        assert_eq!(gone.unwrap()["values"], json!({ "ccm.a": null }));
        assert!(apply(&prefs, &json!([{ "op": "drop", "key": "ccm.a" }])).is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn imports_from_the_page_never_replace() {
        let d = dir("import");
        let prefs = open(&d).unwrap();
        assert_eq!(local_snapshot(&prefs), None);
        let (first, _) = import(&prefs, &json!({ "mode": "first", "entries": { "ccm.a": "1" } })).unwrap();
        assert_eq!(first["report"]["added"], 1);
        assert!(d.join(core_prefs::FILE).exists());
        assert!(import(&prefs, &json!({ "mode": "replace", "entries": {} })).is_err());
        let (older, event) = import(&prefs, &json!({ "mode": "newer", "entries": { "ccm.a": "2" }, "revs": { "ccm.a": 1 } })).unwrap();
        assert_eq!(older["report"]["skippedOlder"], 1);
        assert!(event.is_none());
        let (newer, event) = import(&prefs, &json!({ "mode": "newer", "entries": { "ccm.a": "2" }, "revs": { "ccm.a": 9 } })).unwrap();
        assert_eq!(newer["report"]["updated"], 1);
        assert_eq!(event.unwrap()["values"], json!({ "ccm.a": "2" }));
        assert_eq!(local_snapshot(&prefs), Some(json!({ "ccm.a": "2" })));
        let _ = std::fs::remove_dir_all(d);
    }
}
