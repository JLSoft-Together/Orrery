use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::Duration;

use core_prefs::{ImportMode, ImportResult, PrefOp, Prefs, Reject};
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
static HELD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static NOTICED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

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

pub fn local_snapshot(prefs: &Prefs, page: impl FnOnce(&str) -> Option<Value>) -> Option<Value> {
    let snap = prefs.snapshot();
    if snap.values.is_empty() && prefs.mode() != core_prefs::BootMode::Serve {
        return None;
    }
    let mut values = json!(snap.values);
    let held = held_keys();
    if !held.is_empty() {
        if let Some(Value::Object(extra)) = page(&held_js(&held)) {
            merge_held(&mut values, &held, extra);
        }
    }
    Some(values)
}

fn held_js(keys: &[String]) -> String {
    format!("(() => {{ const o = {{}}; for (const k of {}) {{ const v = localStorage.getItem(k); if (v !== null) o[k] = v }} return o }})()", json!(keys))
}

fn merge_held(values: &mut Value, held: &[String], extra: serde_json::Map<String, Value>) {
    let Value::Object(out) = values else { return };
    for (k, v) in extra {
        if v.is_string() && held.contains(&k) {
            out.insert(k, v);
        }
    }
}

fn held_keys() -> Vec<String> {
    crate::state::lock(&HELD).iter().cloned().collect()
}

fn oversize(why: Reject) -> bool {
    matches!(why, Reject::TooBig | Reject::TooMany | Reject::TotalTooBig)
}

fn note_rejected(prefs: &Prefs, accepted: &BTreeMap<String, u64>, notify: bool) -> Value {
    let mut held = crate::state::lock(&HELD);
    let mut noticed = crate::state::lock(&NOTICED);
    for key in accepted.keys() {
        held.remove(key);
        noticed.remove(key);
    }
    let mut notice = Vec::new();
    for (key, why) in prefs.take_rejected() {
        eprintln!("[shell] prefs rejected {key}: {why:?}");
        if oversize(why) {
            held.insert(key.clone());
            if notify && noticed.insert(key.clone()) {
                notice.push(key);
            }
        }
    }
    json!({ "held": *held, "notice": notice })
}

fn with_notes(mut reply: Value, notes: Value) -> Value {
    if let (Value::Object(r), Value::Object(n)) = (&mut reply, notes) {
        r.extend(n);
    }
    reply
}

fn restore_ops(p: &Value) -> Vec<PrefOp> {
    let sets = p.get("sets").and_then(Value::as_object);
    let mut ops: Vec<PrefOp> = sets
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| v.as_str().map(|v| PrefOp::Set { key: k.clone(), value: v.to_owned() }))
        .collect();
    let removes = p.get("removes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    ops.extend(removes.filter(|k| !sets.is_some_and(|s| s.contains_key(*k))).map(|k| PrefOp::Remove { key: k.to_owned() }));
    ops
}

pub fn restore(app: &AppHandle, p: &Value) -> Value {
    let shell = app.state::<Shell>();
    let prefs = &shell.prefs;
    if prefs.read_only() {
        return json!({ "ok": false });
    }
    let before = prefs.rev();
    let done = match prefs.apply(&restore_ops(p)) {
        Ok(done) => done,
        Err(e) => {
            eprintln!("[shell] prefs restore: {e}");
            return json!({ "ok": false });
        }
    };
    note_rejected(prefs, &done.revs, false);
    if let Err(e) = prefs.flush() {
        eprintln!("[shell] prefs restore flush: {e}");
        return json!({ "ok": false });
    }
    if let Some(payload) = (done.rev != before).then(|| changed(prefs, &done.revs, done.rev)).flatten() {
        let _ = app.emit(CHANGED, payload);
    }
    json!({ "ok": true, "rejected": done.rejected })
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
    let notes = note_rejected(prefs, &done.revs, true);
    let event = (done.rev != before).then(|| changed(prefs, &done.revs, done.rev)).flatten();
    Ok((with_notes(json!(done), notes), event))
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
    let notes = note_rejected(prefs, &done.revs, true);
    let rev = prefs.rev();
    let event = (rev != before).then(|| changed(prefs, &done.revs, rev)).flatten();
    Ok((with_notes(json!(done), notes), event))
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
        assert_eq!(local_snapshot(&prefs, |_| None), None);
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
        assert_eq!(local_snapshot(&prefs, |_| None), Some(json!({ "ccm.a": "2" })));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn oversize_values_are_held_noticed_once_and_kept_for_the_backup() {
        let d = dir("held");
        let prefs = open(&d).unwrap();
        let big = "x".repeat(core_prefs::MAX_VALUE + 1);
        let (reply, _) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.heldBig", "value": big }, { "op": "set", "key": "ccm.small", "value": "1" }])).unwrap();
        assert!(reply["held"].as_array().unwrap().contains(&json!("ccm.heldBig")));
        assert_eq!(reply["notice"], json!(["ccm.heldBig"]));
        let (again, _) = import(&prefs, &json!({ "mode": "merge", "entries": { "ccm.heldBig": big } })).unwrap();
        assert!(again["held"].as_array().unwrap().contains(&json!("ccm.heldBig")));
        assert_eq!(again["notice"], json!([]));
        let mut asked = String::new();
        let local = local_snapshot(&prefs, |js| {
            asked = js.to_owned();
            Some(json!({ "ccm.heldBig": "page", "ccm.small": "page", "ccm.other": "x" }))
        })
        .unwrap();
        assert!(asked.contains("\"ccm.heldBig\""));
        assert_eq!(local["ccm.heldBig"], json!("page"));
        assert_eq!(local["ccm.small"], json!("1"));
        assert!(local.get("ccm.other").is_none());
        let (fixed, _) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.heldBig", "value": "small" }])).unwrap();
        assert!(!fixed["held"].as_array().unwrap().contains(&json!("ccm.heldBig")));
        let (grown, _) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.heldBig", "value": big }])).unwrap();
        assert_eq!(grown["notice"], json!(["ccm.heldBig"]));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_restore_holds_oversize_keys_quietly_so_the_page_write_gives_the_notice() {
        let d = dir("held-restore");
        let prefs = open(&d).unwrap();
        let big = "x".repeat(core_prefs::MAX_VALUE + 1);
        let done = prefs.apply(&restore_ops(&json!({ "sets": { "ccm.heldRestore": big, "ccm.fine": "1" } }))).unwrap();
        assert_eq!(done.rejected, vec!["ccm.heldRestore".to_string()]);
        let quiet = note_rejected(&prefs, &done.revs, false);
        assert!(quiet["held"].as_array().unwrap().contains(&json!("ccm.heldRestore")));
        assert_eq!(quiet["notice"], json!([]));
        let (page, _) = apply(&prefs, &json!([{ "op": "set", "key": "ccm.heldRestore", "value": big }])).unwrap();
        assert_eq!(page["notice"], json!(["ccm.heldRestore"]));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn restore_ops_set_the_backup_and_remove_only_stale_keys() {
        let ops = restore_ops(&json!({ "sets": { "ccm.a": "1", "ccm.n": 2 }, "removes": ["ccm.a", "ccm.b", 3] }));
        assert_eq!(ops, vec![PrefOp::Set { key: "ccm.a".into(), value: "1".into() }, PrefOp::Remove { key: "ccm.b".into() }]);
        assert!(restore_ops(&json!(null)).is_empty());
    }
}
