pub mod facts;
pub mod plan;
pub mod review;
pub mod runner;
pub mod send;

pub use facts::{file_sha256, list_outputs};

use crate::js;
use crate::preview::paths::{is_absolute, root_key};
use crate::release_check::scan::{find_apps, scan_app, AppTarget};
use crate::release_check::store::Store as ReleaseStore;
use crate::run::manager::RunManager;
use crate::util::now_ms;
use crate::{arg, Ctx, Desk, DeskEnv};
use plan::{android_args, flutter_args, is_green, preflight, Artifact, Limits, Variant};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::sync::Arc;

pub const MODULE: &str = "releaseBuild";

pub(crate) fn fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

pub(crate) fn root_of(ctx: &Ctx, root: &Value) -> Result<String, Value> {
    let Some(r) = root.as_str().filter(|r| js::len(r) <= 4096 && is_absolute(r)) else { return Err(fail("invalid")) };
    ctx.host("gate.dir", json!({"dir": r})).ok().and_then(|v| v.as_str().map(String::from)).ok_or_else(|| fail("denied"))
}

struct Planned {
    target: AppTarget,
    value: Value,
    noads: Option<(String, bool)>,
}

fn plan_app(target: AppTarget, store: &ReleaseStore) -> Planned {
    let scanned = scan_app(&target, store);
    let findings: Vec<Value> = scanned["findings"].as_array().cloned().unwrap_or_default();
    let key = facts::key_fact(&target);
    let rows = preflight(&findings, &key);
    let noads = facts::noads_of(&target);
    let mut variants = vec!["release"];
    if noads.is_some() {
        variants.push("noAds");
    }
    let value = json!({
        "kind": target.kind,
        "dir": target.dir,
        "name": target.name,
        "version": scanned["version"],
        "variants": variants,
        "noAds": noads.as_ref().map(|(n, flavor)| json!({"name": n, "flavor": flavor})),
        "rows": rows,
        "green": is_green(&rows),
    });
    Planned { target, value, noads }
}

fn plan_all(root: &str, store: &ReleaseStore) -> Vec<Planned> {
    find_apps(root).into_iter().map(|t| plan_app(t, store)).collect()
}

fn config_id(dir: &str) -> String {
    let mut h = Sha1::new();
    h.update(root_key(dir).as_bytes());
    let hex: String = h.finalize().iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!("release-build-{hex}")
}

fn session_config(p: &Planned, variant: Variant, artifact: Artifact) -> Value {
    let t = &p.target;
    let limits = Limits::from_env(std::env::var("JIN_MAX_THREADS").ok().as_deref(), std::env::var("JIN_MAX_MEM_MB").ok().as_deref());
    let (define, flavor) = match (&p.noads, variant) {
        (Some((n, false)), Variant::NoAds) => (Some(n.as_str()), None),
        (Some((n, true)), Variant::NoAds) => (None, Some(n.as_str())),
        _ => (None, None),
    };
    let argv = if t.kind == "flutter" { flutter_args(artifact, define) } else { android_args(&t.name, artifact, flavor, &limits) };
    let label = match variant {
        Variant::Release => "release",
        Variant::NoAds => "NO ADS",
    };
    let name = if t.kind == "flutter" { t.name.clone() } else { crate::util::basename(&t.dir) };
    json!({
        "id": config_id(&t.dir),
        "name": format!("Release {name} ({label}, {})", artifact.ext().to_uppercase()),
        "type": "release",
        "projectKind": t.kind,
        "cwd": t.dir,
        "gradleRoot": t.gradle_root,
        "mode": "release",
        "argv": argv,
        "artifact": artifact.ext(),
        "variant": variant.id(),
        "flavor": flavor,
        "outDirs": facts::out_dirs(t),
        "appId": name,
        "env": {},
    })
}

fn start(ctx: &Ctx, store: &ReleaseStore, m: &RunManager, req: &Value) -> Value {
    let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let (Some(variant), Some(artifact)) = (req["variant"].as_str().and_then(Variant::parse), req["artifact"].as_str().and_then(Artifact::parse)) else { return fail("invalid") };
    let Some(app) = req["app"].as_str() else { return fail("invalid") };
    let Some(p) = plan_all(&root, store).into_iter().find(|p| root_key(&p.target.dir) == root_key(app)) else { return fail("no-app") };
    if p.value["green"] != json!(true) {
        return json!({"ok": false, "error": "preflight", "app": p.value});
    }
    if variant == Variant::NoAds && p.noads.is_none() {
        return fail("variant");
    }
    let cfg = session_config(&p, variant, artifact);
    m.start_release(&root, &cfg).to_value()
}

fn info(ctx: &Ctx, data_dir: &std::path::Path, req: &Value) -> Value {
    let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let file = match send::file_in(&root, &req["path"]) {
        Ok(f) => f,
        Err(v) => return v,
    };
    let Ok(meta) = std::fs::metadata(&file) else { return fail("missing") };
    let size = meta.len();
    let key = format!("{}|{}|{}", root_key(&file), size, crate::util::mtime_ms(&meta) as i64);
    let doc = crate::build_check::store::Store::new(data_dir).load(&root);
    let kind = if file.to_ascii_lowercase().ends_with(".aab") { "aab" } else { "apk" };
    let own = doc.history.iter().rev().find(|e| e["key"].as_str() == Some(key.as_str()));
    let app = own.and_then(|e| e["applicationId"].as_str());
    let prev = plan::previous_entry(&doc.history, &key, kind, app);
    let prev_size = prev.and_then(|e| e["fileSize"].as_u64());
    json!({
        "ok": true,
        "path": file,
        "name": crate::util::basename(&file),
        "kind": kind,
        "size": size,
        "sha256": file_sha256(&file),
        "applicationId": app,
        "versionName": own.map(|e| e["versionName"].clone()).unwrap_or(Value::Null),
        "versionCode": own.map(|e| e["versionCode"].clone()).unwrap_or(Value::Null),
        "prev": prev.map(|e| json!({"name": e["name"], "versionName": e["versionName"], "fileSize": e["fileSize"], "at": e["at"]})),
        "delta": plan::size_delta(prev_size, size),
    })
}

pub fn register(desk: &mut Desk, env: &DeskEnv, m: &RunManager) {
    let store = Arc::new(ReleaseStore::new(&env.data_dir));
    let reviews = Arc::new(review::Store::new(&env.data_dir));
    let data_dir = env.data_dir.clone();
    let caller = desk.caller();

    let s = store.clone();
    desk.on(MODULE, "ccm:release-build-plan", move |ctx, args| {
        let root = match root_of(ctx, arg(args, 0)) {
            Ok(r) => r,
            Err(v) => return Ok(v),
        };
        let apps: Vec<Value> = plan_all(&root, &s).into_iter().map(|p| p.value).collect();
        Ok(json!({"ok": true, "root": root, "apps": apps, "at": now_ms() as i64}))
    });

    let (s, mm) = (store, m.clone());
    desk.on(MODULE, "ccm:release-build-start", move |ctx, args| Ok(start(ctx, &s, &mm, arg(args, 0))));

    let d = data_dir;
    desk.on(MODULE, "ccm:release-build-info", move |ctx, args| Ok(info(ctx, &d, arg(args, 0))));

    let c = caller;
    desk.on(MODULE, "ccm:release-send", move |ctx, args| Ok(send::send(ctx, &c, arg(args, 0))));

    let r = reviews.clone();
    desk.on(MODULE, "ccm:release-review-list", move |ctx, args| {
        let root = match root_of(ctx, arg(args, 0).get("root").unwrap_or(&Value::Null)) {
            Ok(x) => x,
            Err(v) => return Ok(v),
        };
        Ok(json!({"ok": true, "items": r.load(&root)}))
    });

    let r = reviews;
    desk.on(MODULE, "ccm:release-review-set", move |ctx, args| {
        let req = arg(args, 0);
        let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
            Ok(x) => x,
            Err(v) => return Ok(v),
        };
        let mut items = r.load(&root);
        if let Err(e) = review::set_status(&mut items, &req["app"], &req["version"], &req["status"], now_ms() as i64) {
            return Ok(fail(e));
        }
        if !r.save(&root, &items) {
            return Ok(fail("write-failed"));
        }
        Ok(json!({"ok": true, "items": items}))
    });
}
