use serde::{Deserialize, Serialize};

use crate::js::js_trim;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookRow {
    pub id: String,
    pub event: String,
    pub matcher: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
    pub timeout: Option<f64>,
    #[serde(rename = "async")]
    pub is_async: bool,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_enabled: Option<bool>,
    pub orrery: bool,
    pub enabled: bool,
    pub toggleable: bool,
    pub testable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HookGroup {
    pub event: String,
    pub rows: Vec<HookRow>,
    pub active: usize,
}

pub fn is_active(r: &HookRow) -> bool {
    r.enabled && r.plugin_enabled != Some(false)
}

pub fn group_by_event(rows: &[HookRow]) -> Vec<HookGroup> {
    let mut out: Vec<HookGroup> = Vec::new();
    for row in rows {
        if out.last().is_none_or(|g| g.event != row.event) {
            out.push(HookGroup { event: row.event.clone(), rows: Vec::new(), active: 0 });
        }
        let g = out.last_mut().expect("group just pushed");
        g.rows.push(row.clone());
        if is_active(row) {
            g.active += 1;
        }
    }
    out
}

pub fn filter_rows(rows: &[HookRow], query: &str) -> Vec<HookRow> {
    let q = js_trim(query).to_lowercase();
    if q.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|r| [r.event.as_str(), r.matcher.as_deref().unwrap_or(""), r.text.as_str(), r.plugin.as_deref().unwrap_or(""), r.source.as_str()].iter().any(|s| s.to_lowercase().contains(&q)))
        .cloned()
        .collect()
}
