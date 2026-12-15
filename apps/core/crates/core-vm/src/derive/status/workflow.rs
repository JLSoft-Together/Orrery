use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::derive::header::js_round;
use crate::js::{collapse_space, js_trim};

pub const AGENT_STATUS_DIR: &str = ".orrery";
pub const AGENT_STATUS_FILE: &str = "status.json";
pub const AGENT_STATUS_MAX_BYTES: usize = 4096;
pub const AGENT_STATUS_PHASE_MAX: usize = 40;
pub const AGENT_STATUS_NOTE_MAX: usize = 80;
pub const AGENT_STATUS_STALE_MS: f64 = 30.0 * 60_000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStatus {
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub updated_at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkflowStatusEvent {
    pub key: String,
    pub status: Option<WorkflowStatus>,
}

fn unsafe_char(c: char) -> bool {
    matches!(
        c,
        '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
    )
}

pub fn clean_status_text(raw: Option<&Value>, max: usize) -> String {
    let Some(raw) = raw.and_then(Value::as_str) else { return String::new() };
    let safe: String = raw.chars().map(|c| if unsafe_char(c) { ' ' } else { c }).collect();
    let text = collapse_space(&safe);
    let cut: String = js_trim(&text).chars().take(max).collect();
    js_trim(&cut).to_string()
}

fn from_fields(o: &serde_json::Map<String, Value>, updated_at: f64) -> Option<WorkflowStatus> {
    let phase = clean_status_text(o.get("phase"), AGENT_STATUS_PHASE_MAX);
    if phase.is_empty() {
        return None;
    }
    let note = clean_status_text(o.get("note"), AGENT_STATUS_NOTE_MAX);
    let progress = o.get("progress").and_then(Value::as_f64).filter(|p| p.is_finite()).map(|p| p.clamp(0.0, 1.0));
    Some(WorkflowStatus { phase, progress, note: (!note.is_empty()).then_some(note), updated_at })
}

pub fn parse_agent_status(text: &str, updated_at: f64) -> Option<WorkflowStatus> {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let data: Value = serde_json::from_str(body).ok()?;
    from_fields(data.as_object()?, updated_at)
}

pub fn is_status_stale(updated_at: f64, now_ms: f64) -> bool {
    now_ms - updated_at >= AGENT_STATUS_STALE_MS
}

pub fn clean_agent_status(raw: &Value) -> Option<WorkflowStatus> {
    let o = raw.as_object()?;
    let updated_at = o.get("updatedAt").and_then(Value::as_f64).filter(|u| u.is_finite())?;
    from_fields(o, updated_at)
}

pub fn parse_status_event(raw: &Value) -> Option<WorkflowStatusEvent> {
    let o = raw.as_object()?;
    let key = o.get("key").and_then(Value::as_str).filter(|k| !k.is_empty())?.to_string();
    match o.get("status") {
        None | Some(Value::Null) => Some(WorkflowStatusEvent { key, status: None }),
        Some(s) => clean_agent_status(s).map(|status| WorkflowStatusEvent { key, status: Some(status) }),
    }
}

pub fn progress_pct(progress: Option<f64>) -> Option<i64> {
    progress.map(|p| js_round(p * 100.0) as i64)
}
