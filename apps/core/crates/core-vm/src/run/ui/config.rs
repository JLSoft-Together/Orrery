use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::OnceLock;

use serde_json::{json, Value};

use super::types::*;
use crate::js::js_trim;
use crate::js_re::Re;

fn is_env_key(k: &str) -> bool {
    let mut it = k.chars();
    it.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && it.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_word(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn config_issues(cfg: &Value, rows: &[EnvRow]) -> Vec<ConfigIssue> {
    let s = |k: &str| cfg.get(k).and_then(Value::as_str);
    let issue = |code: &str, name: Option<&str>| ConfigIssue { code: code.into(), name: name.map(String::from) };
    let mut out = Vec::new();
    if js_trim(s("name").unwrap_or("")).is_empty() {
        out.push(issue("name", None));
    }
    let mut seen = HashSet::new();
    for r in rows {
        let key = js_trim(&r.key);
        if key.is_empty() {
            continue;
        }
        if !is_env_key(key) {
            out.push(issue("env", Some(key)));
        } else if seen.contains(key) {
            out.push(issue("envDup", Some(key)));
        }
        seen.insert(key.to_string());
    }
    match s("type") {
        Some("flutter") => {
            if js_trim(s("entrypoint").unwrap_or("")).is_empty() {
                out.push(issue("entrypoint", None));
            }
            if s("flavor").is_some_and(|f| !is_word(f)) {
                out.push(issue("flavor", None));
            }
        }
        Some("android") => {
            if s("module").is_none_or(str::is_empty) {
                out.push(issue("module", None));
            }
            if s("variant").is_none_or(|v| v.is_empty() || !is_word(v)) {
                out.push(issue("variant", None));
            }
        }
        _ => {}
    }
    out
}

pub fn app_modules(p: &AndroidProject) -> Vec<String> {
    p.modules.iter().filter(|m| m.kind == "application" || m.guessed || m.launcher).map(|m| m.path.clone()).collect()
}

pub fn new_config(kind: &str, id: &str, name: &str, projects: &[RunProject], root: &str, templates: Option<&RunTemplates>) -> Value {
    let mut base = json!({ "id": id, "name": name, "shared": false, "env": {}, "beforeLaunch": [] });
    let flutters = || projects.iter().filter_map(|p| if let RunProject::Flutter(f) = p { Some(f) } else { None });
    let androids = || projects.iter().filter_map(|p| if let RunProject::Android(a) = p { Some(a) } else { None });
    let extra = match kind {
        "flutter" => {
            let p = flutters().find(|x| x.kind == "app").or_else(|| flutters().next());
            let entry = p.and_then(|p| p.entrypoints.iter().find(|e| *e == "lib/main.dart").or_else(|| p.entrypoints.first()));
            let t = templates.and_then(|t| t.flutter.as_ref());
            let flavor = t.and_then(|t| t.flavor.as_deref()).filter(|f| !f.is_empty() && p.is_some_and(|p| p.flavors.iter().any(|x| x == f))).unwrap_or("");
            json!({
                "type": "flutter",
                "cwd": p.map_or(root, |p| p.dir.as_str()),
                "entrypoint": entry.map_or("lib/main.dart", String::as_str),
                "device": "selected",
                "mode": t.and_then(|t| t.mode.as_deref()).unwrap_or("debug"),
                "flavor": flavor,
                "args": t.and_then(|t| t.args.as_deref()).unwrap_or(""),
                "attachArgs": "",
            })
        }
        "android" => {
            let p = androids().find(|x| !app_modules(x).is_empty()).or_else(|| androids().next());
            let t = templates.and_then(|t| t.android.as_ref());
            let module = p.and_then(|p| app_modules(p).into_iter().next()).unwrap_or_else(|| ":app".into());
            json!({
                "type": "android",
                "cwd": p.map_or(root, |p| p.dir.as_str()),
                "module": module,
                "variant": t.and_then(|t| t.variant.as_deref()).unwrap_or("debug"),
                "device": "selected",
                "args": t.and_then(|t| t.args.as_deref()).unwrap_or(""),
            })
        }
        _ => json!({ "type": "custom", "cwd": root, "command": "" }),
    };
    if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
        b.extend(e.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    base
}

pub fn clone_config(cfg: &Value) -> Value {
    cfg.clone()
}

pub fn move_item<T: Clone>(list: &[T], i: i64, delta: i64) -> Vec<T> {
    let j = i + delta;
    let n = list.len() as i64;
    if i < 0 || i >= n || j < 0 || j >= n {
        return list.to_vec();
    }
    let mut next = list.to_vec();
    next.swap(i as usize, j as usize);
    next
}

pub fn same_config(a: &Value, b: &Value) -> bool {
    a == b
}

fn id_of(c: &Value) -> String {
    c.get("id").and_then(Value::as_str).unwrap_or("").to_string()
}

pub fn config_changes(original: &[Value], working: &[Value]) -> ConfigChanges {
    let before: HashMap<String, &Value> = original.iter().map(|c| (id_of(c), c)).collect();
    let ids: HashSet<String> = working.iter().map(id_of).collect();
    let changed: Vec<Value> = working.iter().filter(|c| before.get(&id_of(c)).is_none_or(|b| !same_config(b, c))).cloned().collect();
    let removed: Vec<String> = original.iter().map(id_of).filter(|id| !ids.contains(id)).collect();
    if changed.is_empty() && removed.is_empty() {
        return ConfigChanges { save: vec![], remove: vec![] };
    }
    if !original.is_empty() && original.iter().all(|c| id_of(c).starts_with("auto-")) {
        return ConfigChanges { save: working.to_vec(), remove: vec![] };
    }
    ConfigChanges { save: changed, remove: removed }
}

pub fn fits_platforms(device: &RunDevice, platforms: &[String]) -> bool {
    if platforms.is_empty() {
        return true;
    }
    let p = device.platform.as_str();
    let hit = [("android", "android"), ("ios", "ios"), ("web", "web"), ("windows", "windows"), ("darwin", "macos"), ("macos", "macos"), ("linux", "linux")].into_iter().find(|(prefix, _)| p.starts_with(prefix));
    hit.is_none_or(|(_, name)| platforms.iter().any(|x| x == name))
}

pub fn is_error_line(text: &str) -> bool {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| {
        Re::new(
            r"(^|\s)(e: |error:|Error:|ERROR:|FAILURE:|BUILD FAILED|FAILED$|\* What went wrong|Exception\b|Execution failed|Unhandled exception|AAPT: error|Could not resolve)",
            "",
        )
    })
    .is_match(text)
}

pub fn project_mark(p: &RunProject) -> ProjectMark {
    match p {
        RunProject::Flutter(f) => {
            let example = f.example.as_deref().is_some_and(|e| !e.is_empty());
            let runnable = f.kind == "app" || example;
            let reason = match f.kind.as_str() {
                "app" => None,
                "plugin" => Some(if example { "pluginExample" } else { "plugin" }.to_string()),
                other => Some(other.to_string()),
            };
            ProjectMark { kind: "flutter".into(), label: format!("type.{}", f.kind), unsure: !runnable, reason, runnable }
        }
        RunProject::Android(a) => {
            let guessed = a.modules.iter().any(|m| m.guessed);
            let runnable = a.status == "runnable" || a.modules.iter().any(|m| m.launcher);
            let reason = match a.status.as_str() {
                "no-app" => Some("no-app"),
                "unknown" => Some("unknown"),
                _ if guessed => Some("guessed"),
                _ => None,
            };
            ProjectMark { kind: "android".into(), label: format!("framework.{}", a.framework), unsure: a.status != "runnable" || guessed, reason: reason.map(String::from), runnable }
        }
    }
}

pub fn run_step(session: Option<&RunSession>) -> Option<RunStep> {
    let s = session.filter(|s| s.kind == "android")?;
    let at = ["building", "installing", "launching"].iter().position(|x| *x == s.state)?;
    Some(RunStep { n: at + 1, total: 3 })
}
