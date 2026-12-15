pub mod board;
pub mod bump;
pub mod commits;

#[cfg(test)]
mod tests;

use crate::preview::paths::root_key;
use crate::release_build::{fail, root_of};
use crate::release_check::scan::{find_apps, AppTarget};
use crate::release_check::store::Store as ReleaseStore;
use crate::util::{now_ms, write_atomic};
use crate::{arg, Caller, Ctx, Desk, DeskEnv};
use board::{compose, parse_qa_result, Sources};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

pub const MODULE: &str = "releaseBoard";
pub const CONFIRM: &str = "release.confirmBump";
const QA_MD_MAX: u64 = 512 * 1024;

fn call(ctx: &Ctx, caller: &Caller, channel: &str, args: Value) -> Value {
    caller.call(ctx, channel, args).unwrap_or(Value::Null)
}

pub fn latest_qa_run(root: &str) -> Option<(String, Value)> {
    let runs = Path::new(root).join(".jin").join("qa").join("runs");
    let mut stamps: Vec<String> = std::fs::read_dir(&runs)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("QA.md").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| crate::qa_checklist::parse::is_stamp(n))
        .collect();
    stamps.sort();
    let stamp = stamps.pop()?;
    let file = runs.join(&stamp).join("QA.md");
    if std::fs::metadata(&file).map(|m| m.len() > QA_MD_MAX).unwrap_or(true) {
        return None;
    }
    let text = std::fs::read_to_string(&file).ok()?;
    Some((stamp, parse_qa_result(&text)?))
}

fn board(ctx: &Ctx, caller: &Caller, store: &ReleaseStore, req: &Value) -> Value {
    let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let plan = caller.call(ctx, "ccm:release-build-plan", json!([root])).unwrap_or_else(|_| fail("unavailable"));
    let mut released = BTreeMap::new();
    for app in plan["apps"].as_array().cloned().unwrap_or_default() {
        if let Some(dir) = app["dir"].as_str() {
            released.insert(dir.to_string(), store.get(dir).released.unwrap_or(Value::Null));
        }
    }
    let by_root = json!([{"root": root}]);
    let s = Sources {
        root: root.clone(),
        at: now_ms() as i64,
        plan,
        released,
        history: call(ctx, caller, "ccm:build-history", by_root.clone()),
        reviews: call(ctx, caller, "ccm:release-review-list", by_root.clone()),
        git: commits::read(&root),
        checklist: call(ctx, caller, "ccm:qa-checklist-load", json!([{"root": root, "lang": "en"}])),
        qa_run: latest_qa_run(&root),
        scenarios: call(ctx, caller, "ccm:qa-scn-list", by_root.clone()),
        cases: call(ctx, caller, "ccm:qa-case-list", by_root),
        watch: call(ctx, caller, "ccm:qa-watch-state", json!([])),
    };
    compose(&s)
}

fn target(ctx: &Ctx, req: &Value) -> Result<AppTarget, Value> {
    let root = root_of(ctx, req.get("root").unwrap_or(&Value::Null))?;
    let app = req.get("app").and_then(Value::as_str).filter(|a| !a.is_empty() && a.len() <= 4096).ok_or_else(|| fail("invalid"))?;
    find_apps(&root).into_iter().find(|t| root_key(&t.dir) == root_key(app)).ok_or_else(|| fail("no-app"))
}

fn planned(t: &AppTarget) -> Result<bump::Bump, Value> {
    bump::plan_for(t).map_err(fail)
}

fn with_ok(t: &AppTarget, b: &bump::Bump, extra: Value) -> Value {
    let mut v = b.to_value();
    v["ok"] = json!(true);
    v["app"] = json!(t.dir);
    v["name"] = json!(t.name);
    v["kind"] = json!(t.kind);
    if let Value::Object(m) = extra {
        for (k, x) in m {
            v[k] = x;
        }
    }
    v
}

pub fn bump_plan(ctx: &Ctx, req: &Value) -> Value {
    let t = match target(ctx, req) {
        Ok(t) => t,
        Err(v) => return v,
    };
    match planned(&t) {
        Ok(b) => with_ok(&t, &b, json!({})),
        Err(v) => v,
    }
}

pub fn bump_apply(ctx: &Ctx, req: &Value) -> Value {
    let t = match target(ctx, req) {
        Ok(t) => t,
        Err(v) => return v,
    };
    let b = match planned(&t) {
        Ok(b) => b,
        Err(v) => return v,
    };
    if !bump::same_from(&b, req.get("from").unwrap_or(&Value::Null)) {
        return fail("changed");
    }
    let mut ask = b.to_value();
    ask["name"] = json!(t.name);
    if !matches!(ctx.host(CONFIRM, ask), Ok(Value::Bool(true))) {
        return fail("cancelled");
    }
    if write_atomic(Path::new(&b.file), &b.text).is_err() {
        return fail("write-failed");
    }
    with_ok(&t, &b, json!({"written": true}))
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let store = Arc::new(ReleaseStore::new(&env.data_dir));
    let caller = desk.caller();
    desk.on(MODULE, "ccm:release-board", move |ctx, args| Ok(board(ctx, &caller, &store, arg(args, 0))));
    desk.on(MODULE, "ccm:release-bump-plan", |ctx, args| Ok(bump_plan(ctx, arg(args, 0))));
    desk.on(MODULE, "ccm:release-bump-apply", |ctx, args| Ok(bump_apply(ctx, arg(args, 0))));
}
