use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::collate::locale_compare;
use crate::js::js_trim;

pub const FILTER_MIN_ROWS: usize = 8;

pub type Draft = BTreeMap<String, bool>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolRow {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ToolRow {
    fn on(&self) -> bool {
        self.enabled.unwrap_or(false)
    }

    fn is_locked(&self) -> bool {
        self.locked.unwrap_or(false)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolChange {
    pub kind: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UsageData {
    #[serde(default)]
    pub total: f64,
    #[serde(default)]
    pub servers: BTreeMap<String, f64>,
    #[serde(default)]
    pub namespaces: BTreeMap<String, f64>,
}

fn scope_order(scope: Option<&str>) -> u8 {
    match scope {
        Some("project") => 0,
        Some("local") => 1,
        Some("user") => 2,
        Some("plugin") => 3,
        Some("connector") => 4,
        _ => 5,
    }
}

pub fn sort_mcp(rows: &[ToolRow]) -> Vec<ToolRow> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| {
        b.is_locked()
            .cmp(&a.is_locked())
            .then(scope_order(a.scope.as_deref()).cmp(&scope_order(b.scope.as_deref())))
            .then_with(|| locale_compare(&a.name, &b.name))
    });
    out
}

pub fn sort_plugins(rows: &[ToolRow]) -> Vec<ToolRow> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| locale_compare(&a.name, &b.name));
    out
}

pub fn filter_rows(rows: &[ToolRow], query: &str) -> Vec<ToolRow> {
    let q = js_trim(query).to_lowercase();
    if q.is_empty() {
        return rows.to_vec();
    }
    rows.iter().filter(|r| r.name.to_lowercase().contains(&q)).cloned().collect()
}

pub fn show_filter(mcp: usize, plugins: usize) -> bool {
    mcp + plugins > FILTER_MIN_ROWS
}

pub fn with_enabled(rows: &[ToolRow], name: &str, enabled: bool) -> Vec<ToolRow> {
    rows.iter().map(|r| if r.name == name { ToolRow { enabled: Some(enabled), ..r.clone() } } else { r.clone() }).collect()
}

pub fn error_key(code: &str) -> String {
    format!("sessionTools.error.{code}")
}

pub fn can_restart_with_resume(pane_state: Option<&str>, status: Option<&str>) -> bool {
    pane_state == Some("running") && status == Some("idle")
}

pub fn tools_entry_visible(has_api: bool, has_cwd: bool, claude: bool, ended: bool) -> bool {
    has_api && has_cwd && claude && !ended
}

pub fn draft_key(kind: &str, name: &str) -> String {
    format!("{kind}:{name}")
}

pub fn shown_enabled(draft: &Draft, kind: &str, row: &ToolRow) -> bool {
    draft.get(&draft_key(kind, &row.name)).copied().unwrap_or(row.on())
}

pub fn set_draft(draft: &Draft, kind: &str, row: &ToolRow, value: bool) -> Draft {
    let key = draft_key(kind, &row.name);
    let mut next = draft.clone();
    if value == row.on() {
        next.remove(&key);
    } else {
        next.insert(key, value);
    }
    next
}

pub fn pending_changes(draft: &Draft, mcp: &[ToolRow], plugins: &[ToolRow]) -> Vec<ToolChange> {
    let mut out = Vec::new();
    for (kind, rows, check_lock) in [("mcp", mcp, true), ("plugin", plugins, false)] {
        for row in rows {
            let Some(v) = draft.get(&draft_key(kind, &row.name)).copied() else { continue };
            if v != row.on() && !(check_lock && row.is_locked()) {
                out.push(ToolChange { kind: kind.into(), name: row.name.clone(), enabled: v });
            }
        }
    }
    out
}

pub fn draft_of(changes: &[ToolChange]) -> Draft {
    changes.iter().map(|c| (draft_key(&c.kind, &c.name), c.enabled)).collect()
}

pub fn with_changes(rows: &[ToolRow], kind: &str, changes: &[ToolChange]) -> Vec<ToolRow> {
    let hit: BTreeMap<&str, bool> = changes.iter().filter(|c| c.kind == kind).map(|c| (c.name.as_str(), c.enabled)).collect();
    rows.iter().map(|r| match hit.get(r.name.as_str()) { Some(v) => ToolRow { enabled: Some(*v), ..r.clone() }, None => r.clone() }).collect()
}

pub fn group_target(draft: &Draft, kind: &str, rows: &[ToolRow]) -> Option<bool> {
    let free: Vec<&ToolRow> = rows.iter().filter(|r| !r.is_locked()).collect();
    if free.is_empty() {
        return None;
    }
    Some(free.iter().any(|r| !shown_enabled(draft, kind, r)))
}

pub fn set_group(draft: &Draft, kind: &str, rows: &[ToolRow], value: bool) -> Draft {
    rows.iter().filter(|r| !r.is_locked()).fold(draft.clone(), |d, r| set_draft(&d, kind, r, value))
}

pub fn tool_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            out.push(c);
        } else {
            for _ in 0..c.len_utf16() {
                out.push('_');
            }
        }
    }
    out
}

pub fn mcp_calls(usage: &UsageData, name: &str) -> f64 {
    usage.servers.get(&tool_key(name)).copied().unwrap_or(0.0)
}

pub fn plugin_calls(usage: &UsageData, name: &str) -> f64 {
    let base = name.split('@').next().unwrap_or(name);
    let prefix = format!("plugin_{}_", tool_key(base));
    let mut n = usage.namespaces.get(base).copied().unwrap_or(0.0);
    for (k, v) in &usage.servers {
        if k.starts_with(&prefix) {
            n += v;
        }
    }
    n
}

pub fn is_unused(usage: Option<&UsageData>, row: &ToolRow) -> bool {
    usage.is_some_and(|u| u.total > 0.0 && !row.is_locked() && row.on() && mcp_calls(u, &row.name) == 0.0)
}

pub fn unused_draft(draft: &Draft, usage: Option<&UsageData>, rows: &[ToolRow]) -> Draft {
    rows.iter().filter(|r| is_unused(usage, r)).fold(draft.clone(), |d, r| set_draft(&d, "mcp", r, false))
}
