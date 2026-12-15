use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use super::ui::RunSession;

pub const AUTO_RELOAD_DEBOUNCE_MS: u64 = 2000;
pub const AUTO_RELOAD_MIN_GAP_MS: u64 = 8000;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AgentStatusRow {
    pub id: String,
    pub status: String,
}

pub fn agents_finished(prev: &mut HashMap<String, String>, rows: &[AgentStatusRow]) -> Vec<String> {
    let mut finished = Vec::new();
    let mut seen = HashSet::new();
    for r in rows {
        seen.insert(r.id.as_str());
        if prev.get(&r.id).is_some_and(|s| s == "working") && r.status == "idle" {
            finished.push(r.id.clone());
        }
        prev.insert(r.id.clone(), r.status.clone());
    }
    prev.retain(|id, _| seen.contains(id.as_str()));
    finished
}

pub fn auto_reload_action(s: Option<&RunSession>) -> Option<&'static str> {
    let s = s.filter(|s| s.state == "running")?;
    let has_app_id = s.app_id.as_deref().is_some_and(|a| !a.is_empty());
    if (s.kind == "flutter" && s.mode.as_deref() == Some("debug")) || (s.kind == "custom" && has_app_id) {
        return Some("reload");
    }
    (s.kind == "android").then_some("rerun")
}
