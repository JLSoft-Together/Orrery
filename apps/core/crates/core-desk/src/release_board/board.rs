use crate::preview::paths::{is_within, root_key};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub struct Sources {
    pub root: String,
    pub at: i64,
    pub plan: Value,
    pub released: BTreeMap<String, Value>,
    pub history: Value,
    pub reviews: Value,
    pub git: Value,
    pub checklist: Value,
    pub qa_run: Option<(String, Value)>,
    pub scenarios: Value,
    pub cases: Value,
    pub watch: Value,
}

fn ok(v: &Value) -> bool {
    v.get("ok") == Some(&Value::Bool(true))
}

fn text_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn num(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

pub fn version_label(version: &Value) -> String {
    let Some(name) = version["name"].as_str().filter(|s| !s.is_empty()) else { return String::new() };
    match text_of(&version["code"]) {
        Some(c) => format!("{name} ({c})"),
        None => name.to_string(),
    }
}

pub fn parse_qa_result(md: &str) -> Option<Value> {
    let line = md.lines().find_map(|l| l.trim().strip_prefix("- Result:"))?;
    let mut words = line.split_whitespace();
    let fails: u64 = words.next()?.parse().ok()?;
    let rest = line.split(',').nth(1)?.split_whitespace().next()?;
    let (checked, total) = rest.split_once('/')?;
    Some(json!({"fails": fails, "checked": checked.parse::<u64>().ok()?, "total": total.parse::<u64>().ok()?}))
}

fn preflight(app: &Value) -> Value {
    let rows = app["rows"].as_array().cloned().unwrap_or_default();
    let count = |s: &str| rows.iter().filter(|r| r["status"] == s).count();
    json!({"green": app["green"] == Value::Bool(true), "fail": count("fail"), "warn": count("warn")})
}

fn last_build(dir: &str, history: &Value) -> Value {
    let Some(entries) = history["entries"].as_array() else { return Value::Null };
    let Some(e) = entries.iter().find(|e| e["path"].as_str().is_some_and(|p| is_within(dir, p))) else { return Value::Null };
    json!({
        "name": e["name"].as_str().unwrap_or(""),
        "path": e["path"],
        "kind": e["kind"].as_str().unwrap_or(""),
        "status": e["status"].as_str().unwrap_or("unknown"),
        "versionName": text_of(&e["versionName"]),
        "versionCode": text_of(&e["versionCode"]),
        "fileSize": e["fileSize"].as_f64(),
        "at": e["at"].as_f64().unwrap_or(0.0),
        "skipped": e["skipped"] == Value::Bool(true),
    })
}

fn review(root: &str, label: &str, reviews: &Value) -> Value {
    if label.is_empty() {
        return Value::Null;
    }
    let Some(items) = reviews["items"].as_array() else { return Value::Null };
    items
        .iter()
        .find(|i| i["app"].as_str().is_some_and(|a| root_key(a) == root_key(root)) && i["version"] == label)
        .map(|i| json!({"status": i["status"], "since": i["since"], "at": i["at"]}))
        .unwrap_or(Value::Null)
}

fn same_version(build: &Value, version: &Value) -> bool {
    let name = version["name"].as_str();
    name.is_some() && build["versionName"].as_str() == name && build["versionCode"].as_str().map(String::from) == text_of(&version["code"])
}

pub fn steps(pre: &Value, version: &Value, released: &Value, build: &Value) -> Value {
    let check = if num(&pre["fail"]) > 0 {
        "fail"
    } else if num(&pre["warn"]) > 0 {
        "warn"
    } else {
        "done"
    };
    let bumped = matches!((version["code"].as_i64(), released["code"].as_i64()), (Some(c), Some(r)) if c > r);
    let bump = if bumped { "done" } else { "ready" };
    let build_state = if !build.is_null() && same_version(build, version) {
        if build["status"] == "fail" && build["skipped"] != Value::Bool(true) { "fail" } else { "done" }
    } else if check == "fail" {
        "wait"
    } else {
        "ready"
    };
    let send = if build_state == "done" { "ready" } else { "wait" };
    json!([
        {"id": "check", "state": check},
        {"id": "bump", "state": bump},
        {"id": "build", "state": build_state},
        {"id": "send", "state": send},
    ])
}

fn app_row(s: &Sources, app: &Value) -> Value {
    let dir = app["dir"].as_str().unwrap_or("");
    let version = json!({"name": app["version"]["name"], "code": app["version"]["code"]});
    let label = version_label(&version);
    let pre = preflight(app);
    let released = s.released.get(dir).cloned().unwrap_or(Value::Null);
    let build = last_build(dir, &s.history);
    let steps = steps(&pre, &version, &released, &build);
    json!({
        "kind": app["kind"],
        "dir": dir,
        "name": app["name"],
        "version": version,
        "label": label,
        "variants": app["variants"],
        "preflight": pre,
        "released": released,
        "lastBuild": build,
        "review": review(&s.root, &label, &s.reviews),
        "steps": steps,
    })
}

fn checklist(s: &Sources) -> Value {
    if !ok(&s.checklist) {
        return Value::Null;
    }
    let last = s.qa_run.as_ref().map(|(stamp, r)| {
        let mut v = r.clone();
        v["stamp"] = json!(stamp);
        v
    });
    json!({
        "exists": s.checklist["exists"] == Value::Bool(true),
        "source": s.checklist["source"].as_str().unwrap_or("template"),
        "items": s.checklist["items"].as_array().map(|a| a.len()).unwrap_or(0),
        "lastRun": last,
    })
}

fn scenarios(v: &Value) -> Value {
    if !ok(v) {
        return Value::Null;
    }
    let list = v["scenarios"].as_array().cloned().unwrap_or_default();
    let last = &v["last"];
    let last = if last.is_object() {
        let flows = last["flows"].as_array().cloned().unwrap_or_default();
        let passed = flows.iter().filter(|f| f["ok"] == Value::Bool(true)).count();
        json!({"stamp": last["stamp"].as_str().unwrap_or(""), "passed": passed, "failed": flows.len() - passed, "stopped": last["stopped"] == Value::Bool(true)})
    } else {
        Value::Null
    };
    json!({"count": list.len(), "broken": list.iter().filter(|x| !x["error"].is_null()).count(), "running": v["running"] == Value::Bool(true), "last": last})
}

fn cases(v: &Value) -> Value {
    if !ok(v) {
        return Value::Null;
    }
    let list = v["cases"].as_array().cloned().unwrap_or_default();
    let latest = list.first().map(|c| json!({"stamp": c["stamp"].as_str().unwrap_or(""), "crashes": num(&c["crashes"]), "marks": num(&c["marks"])}));
    json!({"count": list.len(), "latest": latest})
}

fn crash(v: &Value) -> Value {
    if !ok(v) {
        return Value::Null;
    }
    let sigs = v["sigs"].as_array().cloned().unwrap_or_default();
    let top = sigs.first();
    json!({
        "live": v["live"].as_array().map(|a| a.len()).unwrap_or(0),
        "sigs": sigs.len(),
        "total": sigs.iter().map(|s| num(&s["count"])).sum::<u64>(),
        "last": top.and_then(|t| t["last"].as_f64()),
        "top": top.and_then(|t| t["exception"].as_str()).map(|e| e.chars().take(120).collect::<String>()),
    })
}

pub fn compose(s: &Sources) -> Value {
    if !ok(&s.plan) {
        return s.plan.clone();
    }
    let apps: Vec<Value> = s.plan["apps"].as_array().map(|a| a.iter().map(|app| app_row(s, app)).collect()).unwrap_or_default();
    json!({
        "ok": true,
        "root": s.root,
        "at": s.at,
        "git": s.git,
        "apps": apps,
        "qa": {"checklist": checklist(s), "scenarios": scenarios(&s.scenarios), "cases": cases(&s.cases)},
        "crash": crash(&s.watch),
    })
}
