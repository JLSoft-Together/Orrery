use std::io::Read;
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::remote::config::now_secs;
use crate::remote::ctx::Host;

pub const STATE: &str = "ccm:remote-machine-state";
pub const PROJECTS_MAX: usize = 6;
pub const AGENTS_MAX: usize = 8;
pub const PIPELINE_MAX: u64 = 64 * 1024;
const NAME_MAX: usize = 80;
const KEY_MAX: usize = 64;
const AGENTS: [&str; 2] = ["claude", "codex"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: String,
    pub agents: Vec<String>,
}

pub fn cut(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect()
}

pub fn usable_root(cwd: &str) -> Option<String> {
    let t = cwd.trim_end_matches(['/', '\\']);
    let abs = t.starts_with('/') || t.as_bytes().get(1) == Some(&b':');
    (abs && !t.is_empty() && t.len() <= 4096 && !t.starts_with("//") && !t.starts_with("\\\\") && !t.contains('\0')).then(|| t.to_owned())
}

pub fn valid_key(k: &str) -> bool {
    !k.is_empty() && k.len() <= KEY_MAX && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':' || b == b'.')
}

pub fn projects_of(summary: &Value) -> (usize, Vec<Project>) {
    let mut panes = 0;
    let mut out: Vec<Project> = Vec::new();
    for tab in summary.get("tabs").and_then(Value::as_array).into_iter().flatten() {
        for pane in tab.get("panes").and_then(Value::as_array).into_iter().flatten() {
            panes += 1;
            if pane.get("kind").and_then(Value::as_str).unwrap_or("term") != "term" {
                continue;
            }
            let Some(root) = pane.get("cwd").and_then(Value::as_str).and_then(usable_root) else { continue };
            let idx = match out.iter().position(|p| p.root == root) {
                Some(i) => i,
                None if out.len() < PROJECTS_MAX => {
                    out.push(Project { root, agents: Vec::new() });
                    out.len() - 1
                }
                None => continue,
            };
            let agent = pane.get("agent").and_then(Value::as_str).unwrap_or("");
            let key = pane.get("key").and_then(Value::as_str).unwrap_or("");
            let p = &mut out[idx];
            if AGENTS.contains(&agent) && valid_key(key) && p.agents.len() < AGENTS_MAX && !p.agents.iter().any(|k| k == key) {
                p.agents.push(key.to_owned());
            }
        }
    }
    (panes, out)
}

pub fn name_of(root: &str) -> String {
    cut(root.rsplit(['/', '\\']).next().unwrap_or(""), NAME_MAX)
}

pub fn pipeline_left(text: &str) -> u64 {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return 0 };
    let status = v.get("status").and_then(Value::as_str).unwrap_or("running");
    if !matches!(status, "running" | "waiting") {
        return 0;
    }
    v.get("phases").and_then(Value::as_array).map_or(0, |a| a.iter().take(60).filter(|p| p.get("status").and_then(Value::as_str) != Some("done")).count() as u64)
}

pub fn read_pipeline(root: &str) -> u64 {
    let path = Path::new(root).join(".planning").join("pipeline.json");
    let Ok(meta) = std::fs::symlink_metadata(&path) else { return 0 };
    if !meta.is_file() || meta.len() > PIPELINE_MAX {
        return 0;
    }
    let mut text = String::new();
    match std::fs::File::open(&path).and_then(|f| f.take(PIPELINE_MAX).read_to_string(&mut text)) {
        Ok(_) => pipeline_left(&text),
        Err(_) => 0,
    }
}

pub fn git_fields(raw: &Value, out: &mut Map<String, Value>) {
    if raw.get("ok") != Some(&Value::Bool(true)) {
        return;
    }
    if let Some(b) = raw.get("branch").and_then(Value::as_str).filter(|b| !b.is_empty()) {
        out.insert("branch".into(), json!(cut(b, NAME_MAX)));
    }
    if raw.get("upstream").is_some_and(|u| u.as_str().is_some_and(|s| !s.is_empty())) {
        for k in ["ahead", "behind"] {
            if let Some(n) = raw.get(k).and_then(Value::as_u64) {
                out.insert(k.into(), json!(n));
            }
        }
    }
}

pub fn handoff_field(raw: &Value) -> Option<Value> {
    let first = raw.as_array()?.first()?;
    let name = first.get("name").and_then(Value::as_str).filter(|n| n.starts_with("HANDOFF") && n.ends_with(".md") && n.len() <= 200 && !n.contains(['/', '\\']))?;
    let at = first.get("modifiedAt").and_then(Value::as_u64)?;
    Some(json!({ "name": cut(name, 200), "at": at }))
}

fn raw_of(env: Value) -> Option<Value> {
    env.get("raw").cloned()
}

pub fn project_value(host: &dyn Host, owner: &str, p: &Project) -> Value {
    let mut out = Map::new();
    out.insert("name".into(), json!(name_of(&p.root)));
    if let Some(raw) = raw_of(host.viewer(owner, "ccm:changes-status", json!([p.root]), &[])) {
        git_fields(&raw, &mut out);
    }
    if let Some(h) = raw_of(host.viewer(owner, "ccm:handoff-list", json!([p.root]), &[])).as_ref().and_then(handoff_field) {
        out.insert("handoff".into(), h);
    }
    out.insert("pipeline".into(), json!(read_pipeline(&p.root)));
    out.insert("agents".into(), json!(p.agents));
    Value::Object(out)
}

pub fn reply(host: &dyn Host, owner: &str, summary: Option<&Value>) -> Value {
    let Some(summary) = summary else { return json!({ "error": "offline" }) };
    let (panes, projects) = projects_of(summary);
    let list: Vec<Value> = projects.iter().map(|p| project_value(host, owner, p)).collect();
    json!({ "raw": { "at": now_secs(), "panes": panes, "projects": list } })
}

#[cfg(test)]
#[path = "machine_state_tests.rs"]
mod tests;
