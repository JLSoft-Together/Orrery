pub mod delta;
pub mod parse;
pub mod scan;
pub mod store;

use crate::apk::analyze::{analyze_apk, is_apk_name};
use crate::js;
use crate::preview::paths::{is_absolute, is_within, real_or_null, root_key};
use crate::run::android::deps::FsEnvDeps;
use crate::run::proc::process_env;
use crate::run::settings::SettingsStore;
use crate::release_check::sign::{find_sign_tools, read_signer, Outcome, ToolsOpts};
use crate::util::{mtime_ms, now_ms, uuid};
use crate::{arg, Ctx, Desk, DeskEnv};
use parse::{evaluate, overall, CertFact, Facts, Status};
use scan::scan_test_ads;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use store::{Doc, Store};

pub const MODULE: &str = "buildCheck";
const PICKED_MAX: usize = 50;

struct State {
    store: Store,
    data_dir: std::path::PathBuf,
    picked: Mutex<VecDeque<String>>,
    busy: Mutex<()>,
}

fn fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

pub fn machine_label() -> String {
    let host = ["COMPUTERNAME", "HOSTNAME", "HOST"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_else(|| "local".into());
    format!("{}:{}", std::env::consts::OS, js::slice(&host, 48))
}

fn root_of(ctx: &Ctx, root: &Value) -> Result<String, Value> {
    let Some(r) = root.as_str().filter(|r| js::len(r) <= 4096 && is_absolute(r)) else { return Err(fail("invalid")) };
    ctx.host("gate.dir", json!({"dir": r})).ok().and_then(|v| v.as_str().map(String::from)).ok_or_else(|| fail("denied"))
}

fn file_of(st: &State, ctx: &Ctx, dir: &str, path: &Value) -> Result<String, Value> {
    let Some(p) = path.as_str().filter(|s| js::len(s) <= 4096 && is_absolute(s) && is_apk_name(s)) else { return Err(fail("invalid")) };
    let Some(real) = real_or_null(p) else { return Err(fail("missing")) };
    if !is_apk_name(&real) {
        return Err(fail("invalid"));
    }
    if is_within(dir, &real) || st.picked.lock().unwrap().contains(&root_key(&real)) {
        return Ok(real);
    }
    ctx.host("gate.file", json!({"path": real})).ok().and_then(|v| v.as_str().map(|_| real.clone())).ok_or_else(|| fail("denied"))
}

fn cert_fact(st: &State, root: &str, file: &str, remembered: Option<String>) -> (CertFact, Option<String>, Option<String>) {
    let settings = SettingsStore::load(&st.data_dir, cfg!(windows)).get();
    let env = process_env();
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let tools = find_sign_tools(&ToolsOpts { jdk_setting: settings.jdk.as_deref(), sdk_setting: settings.android_sdk.as_deref(), env: &env, win: cfg!(windows), home: &home }, &FsEnvDeps);
    for t in [&tools.java, &tools.keytool, &tools.apksigner_jar].into_iter().flatten() {
        if is_within(root, t) {
            return (CertFact::Unreadable("no-jdk"), None, None);
        }
    }
    match read_signer(file, &tools, &FsEnvDeps) {
        Outcome::Ok { sha256, subject, debug_key } => (CertFact::Signed { sha256: sha256.clone(), debug_key, remembered }, Some(sha256), subject),
        Outcome::Err("unsigned") => (CertFact::Unsigned, None, None),
        Outcome::Err("no-jdk") => (CertFact::Unreadable("no-jdk"), None, None),
        Outcome::Err("no-apksigner") => (CertFact::Unreadable("no-apksigner"), None, None),
        Outcome::Err(_) => (CertFact::Unreadable("failed"), None, None),
    }
}

fn summary(e: &Value) -> Value {
    let mut v = e.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("files");
    }
    v
}

fn build_key(file: &str, size: u64, mtime: f64) -> String {
    format!("{}|{}|{}", root_key(file), size, mtime as i64)
}

fn cached_check(st: &State, root: &str, file: &str) -> Option<Value> {
    let meta = std::fs::metadata(file).ok().filter(|m| m.is_file())?;
    let key = build_key(file, meta.len(), mtime_ms(&meta));
    let doc = st.store.load(root);
    let entry = doc.find(&key)?;
    let skipped = doc.is_skipped(&key);
    Some(json!({"ok": true, "entry": summary(entry), "skipped": skipped, "blocked": entry["status"] == "fail" && !skipped, "cached": true}))
}

fn run_check(st: &State, root: &str, file: &str) -> Result<Value, Value> {
    let _guard = st.busy.lock().unwrap();
    let meta = std::fs::metadata(file).ok().filter(|m| m.is_file()).ok_or_else(|| fail("missing"))?;
    let key = build_key(file, meta.len(), mtime_ms(&meta));
    let snap = analyze_apk(file, now_ms()).map_err(|e| fail(e.code()))?;
    let m = snap.report.get("manifest").cloned().unwrap_or(Value::Null);
    let app_id = m.get("pkg").and_then(Value::as_str).unwrap_or("").to_string();
    let mut doc = st.store.load(root);
    let remembered = if app_id.is_empty() { None } else { doc.cert(&app_id) };
    let test_ads = scan_test_ads(file);
    let (cert, sha, subject) = cert_fact(st, root, file, remembered);
    let debug_key = matches!(&cert, CertFact::Signed { debug_key: true, .. });
    let debuggable = m.get("debuggable").and_then(Value::as_bool).unwrap_or(false);
    let rows = evaluate(&Facts { manifest: !m.is_null(), debuggable, test_ads: test_ads.clone(), cert: cert.clone() });
    let status = overall(&rows);
    if let (CertFact::Signed { remembered: None, debug_key: false, .. }, Some(sha), false) = (&cert, &sha, app_id.is_empty()) {
        doc.set_cert(&app_id, sha, now_ms() as i64);
    }
    let kind = snap.report["kind"].clone();
    let files: Vec<Value> = {
        let mut f = snap.files.clone();
        f.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        f.iter().take(FILES_KEPT).map(|(n, c, s)| json!([n, c, s])).collect()
    };
    let entry = json!({
        "id": uuid(),
        "key": key,
        "at": now_ms() as i64,
        "machine": machine_label(),
        "path": file,
        "name": snap.report["name"],
        "kind": kind,
        "applicationId": if app_id.is_empty() { Value::Null } else { json!(app_id) },
        "versionName": m.get("versionName").cloned().unwrap_or(Value::Null),
        "versionCode": m.get("versionCode").cloned().unwrap_or(Value::Null),
        "minSdk": m.get("minSdk").cloned().unwrap_or(Value::Null),
        "targetSdk": m.get("targetSdk").cloned().unwrap_or(Value::Null),
        "debuggable": if m.is_null() { Value::Null } else { json!(debuggable) },
        "permissions": m.get("permissions").cloned().unwrap_or(Value::Null),
        "fileSize": snap.report["fileSize"],
        "compressed": snap.report["compressed"],
        "size": snap.report["size"],
        "dexMethods": snap.report["dexMethods"],
        "testAds": test_ads,
        "certSha": sha,
        "certSubject": subject,
        "certDebug": debug_key,
        "status": status.id(),
        "checks": rows,
        "files": files,
        "filesTruncated": snap.files.len() > FILES_KEPT,
    });
    doc.record(entry.clone());
    st.store.save(root, &doc);
    let skipped = doc.is_skipped(&key);
    Ok(json!({"ok": true, "entry": summary(&entry), "skipped": skipped, "blocked": status == Status::Fail && !skipped}))
}

const FILES_KEPT: usize = 1500;

fn pick_list(st: &State, real: &str) {
    let mut list = st.picked.lock().unwrap();
    if list.len() >= PICKED_MAX {
        list.pop_front();
    }
    list.retain(|k| *k != root_key(real));
    list.push_back(root_key(real));
}

fn doc_for(st: &State, ctx: &Ctx, req: &Value) -> Result<(String, Doc), Value> {
    let dir = root_of(ctx, req.get("root").unwrap_or(&Value::Null))?;
    let doc = st.store.load(&dir);
    Ok((dir, doc))
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let st = Arc::new(State { store: Store::new(&env.data_dir), data_dir: env.data_dir.clone(), picked: Mutex::new(VecDeque::new()), busy: Mutex::new(()) });

    let s = st.clone();
    desk.on(MODULE, "ccm:build-pick", move |ctx, args| {
        let near = arg(args, 0);
        let dir = near.as_str().filter(|n| is_absolute(n)).and_then(|_| root_of(ctx, near).ok());
        let picked = ctx.host("apk.pick", json!({"defaultPath": dir}))?;
        let Some(file) = picked.as_str().filter(|f| is_apk_name(f)) else { return Ok(Value::Null) };
        let Some(real) = real_or_null(file) else { return Ok(Value::Null) };
        pick_list(&s, &real);
        Ok(json!(real))
    });

    let s = st.clone();
    desk.on(MODULE, "ccm:build-check", move |ctx, args| {
        let req = arg(args, 0);
        let dir = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
            Ok(d) => d,
            Err(v) => return Ok(v),
        };
        let file = match file_of(&s, ctx, &dir, req.get("path").unwrap_or(&Value::Null)) {
            Ok(f) => f,
            Err(v) => return Ok(v),
        };
        if req.get("cached") == Some(&Value::Bool(true)) {
            if let Some(hit) = cached_check(&s, &dir, &file) {
                return Ok(hit);
            }
        }
        Ok(run_check(&s, &dir, &file).unwrap_or_else(|v| v))
    });

    let s = st.clone();
    desk.on(MODULE, "ccm:build-skip", move |ctx, args| {
        let req = arg(args, 0);
        let (dir, mut doc) = match doc_for(&s, ctx, req) {
            Ok(x) => x,
            Err(v) => return Ok(v),
        };
        let Some(id) = req.get("id").and_then(Value::as_str) else { return Ok(fail("invalid")) };
        let Some(entry) = doc.find_id(id).cloned() else { return Ok(fail("invalid")) };
        let key = entry["key"].as_str().unwrap_or("").to_string();
        doc.skip(&key);
        if let (Some(app), Some(sha), false) = (entry["applicationId"].as_str(), entry["certSha"].as_str(), entry["certDebug"] == json!(true)) {
            doc.set_cert(app, sha, now_ms() as i64);
        }
        if !s.store.save(&dir, &doc) {
            return Ok(fail("read-failed"));
        }
        Ok(json!({"ok": true, "skipped": true, "id": id}))
    });

    let s = st.clone();
    desk.on(MODULE, "ccm:build-history", move |ctx, args| {
        let (_, doc) = match doc_for(&s, ctx, arg(args, 0)) {
            Ok(x) => x,
            Err(v) => return Ok(v),
        };
        let mut list: Vec<Value> = doc.history.iter().map(|e| {
            let mut v = summary(e);
            v["skipped"] = json!(doc.is_skipped(e["key"].as_str().unwrap_or("")));
            v
        }).collect();
        list.reverse();
        Ok(json!({"ok": true, "machine": machine_label(), "entries": list}))
    });

    let s = st;
    desk.on(MODULE, "ccm:build-compare", move |ctx, args| {
        let req = arg(args, 0);
        let (_, doc) = match doc_for(&s, ctx, req) {
            Ok(x) => x,
            Err(v) => return Ok(v),
        };
        let get = |k: &str| req.get(k).and_then(Value::as_str).and_then(|id| doc.find_id(id));
        let (Some(x), Some(y)) = (get("a"), get("b")) else { return Ok(fail("invalid")) };
        if !delta::same_machine(x, y) || x["machine"].as_str() != Some(machine_label().as_str()) {
            return Ok(fail("machine"));
        }
        let (before, after) = if x["at"].as_i64() <= y["at"].as_i64() { (x, y) } else { (y, x) };
        let mut out = delta::compare(before, after);
        out["ok"] = json!(true);
        out["before"] = summary(before);
        out["after"] = summary(after);
        Ok(out)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cached_check_reuses_the_recorded_entry_of_the_same_file_only() {
        let d = std::env::temp_dir().join(format!("ccm-bcache-{}", uuid()));
        std::fs::create_dir_all(&d).unwrap();
        let st = State { store: Store::new(&d), data_dir: d.clone(), picked: Mutex::new(VecDeque::new()), busy: Mutex::new(()) };
        let root = d.to_string_lossy().to_string();
        let file = d.join("app.apk");
        std::fs::write(&file, "x").unwrap();
        let path = file.to_string_lossy().to_string();
        assert_eq!(cached_check(&st, &root, &path), None);
        let meta = std::fs::metadata(&file).unwrap();
        let mut doc = st.store.load(&root);
        doc.record(json!({"id": "e1", "key": build_key(&path, meta.len(), mtime_ms(&meta)), "status": "fail", "files": []}));
        st.store.save(&root, &doc);
        let hit = cached_check(&st, &root, &path).unwrap();
        assert_eq!((hit["blocked"].clone(), hit["cached"].clone(), hit["entry"].get("files")), (json!(true), json!(true), None));
        std::fs::write(&file, "longer").unwrap();
        assert_eq!(cached_check(&st, &root, &path), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
