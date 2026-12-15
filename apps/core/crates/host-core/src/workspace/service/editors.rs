use core_vm::agent_tools::overlap::{root_key, CheckoutChanges};
use core_vm::agent_tools::who::{who_is_editing, EditorPane};
use core_vm::workspace::PaneState;
use serde_json::{json, Value};

use super::index::CallerPane;
use super::io::ServiceIo;
use super::model::ModelMirror;

pub const DIRS_MAX: usize = 12;

fn others(io: &dyn ServiceIo, mirror: &ModelMirror, caller_key: Option<&str>) -> Vec<EditorPane> {
    mirror
        .model()
        .panes
        .iter()
        .filter(|p| Some(p.key.as_str()) != caller_key && p.is_term() && p.preset_now() != "shell" && matches!(p.state, PaneState::Running | PaneState::Starting))
        .filter_map(|p| {
            let dir = p.work_cwd().filter(|d| !d.is_empty())?.to_owned();
            let term = p.terminal_id.as_deref().and_then(|t| io.terminal(t)).filter(|t| !t.stale());
            let tab = mirror.tab_name(&p.key);
            let name = term
                .as_ref()
                .and_then(super::io::TermInfo::mcp_name)
                .or_else(|| tab.map(str::to_owned))
                .or_else(|| Some(core_vm::workspace::base_of(&dir).to_owned()).filter(|b| !b.is_empty()))
                .unwrap_or_else(|| "Agent".to_owned());
            Some(EditorPane {
                name,
                agent: p.preset_now().to_owned(),
                status: term.as_ref().map(|t| t.status.clone()),
                dir,
                last_activity_at: term.and_then(|t| t.last_activity_at),
            })
        })
        .collect()
}

fn checkout(v: &Value) -> Option<CheckoutChanges> {
    if v.get("ok") != Some(&json!(true)) {
        return None;
    }
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    let files = v.get("files").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
    Some(CheckoutChanges { root: s("root")?, common: s("common"), branch: s("branch"), files })
}

pub fn editors(io: &dyn ServiceIo, mirror: &ModelMirror, caller: Option<&CallerPane>, args: &Value) -> Value {
    let Some(caller) = caller.filter(|c| !c.cwd.is_empty()) else { return json!({ "ok": false, "error": "caller" }) };
    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
    let others = others(io, mirror, caller.pane_key.as_deref());
    let mut dirs: Vec<(String, String)> = vec![(root_key(&caller.cwd), caller.cwd.clone())];
    for o in &others {
        let k = root_key(&o.dir);
        if dirs.len() < DIRS_MAX && !dirs.iter().any(|d| d.0 == k) {
            dirs.push((k, o.dir.clone()));
        }
    }
    let mut checkouts: Vec<CheckoutChanges> = Vec::new();
    for (_, d) in &dirs {
        let Some(c) = io.desk("ccm:overlap-files", json!([d]), Some(d)).as_ref().and_then(checkout) else { continue };
        if !checkouts.iter().any(|x| root_key(&x.root) == root_key(&c.root)) {
            checkouts.push(c);
        }
    }
    let who = who_is_editing(path, &caller.cwd, &others, &checkouts);
    let mut out = json!({ "ok": true, "tool": "who_is_editing" });
    if let Value::Object(extra) = serde_json::to_value(&who).unwrap_or_default() {
        for (k, v) in extra {
            out[k] = v;
        }
    }
    out
}
