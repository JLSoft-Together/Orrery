use core_store::model::{AgentStatus, TerminalStatus};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::js_trim;

mod workflow;

pub use workflow::{
    clean_agent_status, clean_status_text, is_status_stale, parse_agent_status, parse_status_event, progress_pct, WorkflowStatus,
    WorkflowStatusEvent, AGENT_STATUS_DIR, AGENT_STATUS_FILE, AGENT_STATUS_MAX_BYTES, AGENT_STATUS_NOTE_MAX, AGENT_STATUS_PHASE_MAX,
    AGENT_STATUS_STALE_MS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaitReason {
    Permission,
    Question,
    Other,
}

pub fn wait_reason(waiting_for: Option<&str>) -> WaitReason {
    match waiting_for.map(|w| js_trim(w).to_lowercase()).as_deref() {
        Some("permission prompt" | "sandbox request" | "worker request") => WaitReason::Permission,
        Some("input needed" | "dialog open") => WaitReason::Question,
        _ => WaitReason::Other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MappedTerminalStatus {
    pub status: TerminalStatus,
    pub background_shell: bool,
}

pub fn map_registry_status(raw: Option<&str>) -> MappedTerminalStatus {
    let (status, background_shell) = match raw {
        Some("busy") => (TerminalStatus::Working, false),
        Some("waiting") => (TerminalStatus::Waiting, false),
        Some("shell") => (TerminalStatus::Idle, true),
        Some("idle") => (TerminalStatus::Idle, false),
        _ => (TerminalStatus::Unknown, false),
    };
    MappedTerminalStatus { status, background_shell }
}

pub fn map_task_notification_status(raw: Option<&str>) -> AgentStatus {
    match raw {
        Some("completed") => AgentStatus::Completed,
        Some("failed") => AgentStatus::Error,
        Some("stopped") => AgentStatus::Cancelled,
        _ => AgentStatus::Unknown,
    }
}

pub fn main_agent_status(status: TerminalStatus) -> AgentStatus {
    match status {
        TerminalStatus::Working => AgentStatus::Working,
        TerminalStatus::Waiting => AgentStatus::Waiting,
        TerminalStatus::Idle => AgentStatus::Idle,
        TerminalStatus::Stale => AgentStatus::Completed,
        TerminalStatus::Error => AgentStatus::Error,
        TerminalStatus::Unknown => AgentStatus::Unknown,
    }
}

pub fn normalize_terminal_status(value: &Value) -> TerminalStatus {
    match value.as_str() {
        Some("working") => TerminalStatus::Working,
        Some("waiting") => TerminalStatus::Waiting,
        Some("idle") => TerminalStatus::Idle,
        Some("stale") => TerminalStatus::Stale,
        Some("error") => TerminalStatus::Error,
        _ => TerminalStatus::Unknown,
    }
}

pub fn normalize_agent_status(value: &Value) -> AgentStatus {
    match value.as_str() {
        Some("working") => AgentStatus::Working,
        Some("waiting") => AgentStatus::Waiting,
        Some("idle") => AgentStatus::Idle,
        Some("completed") => AgentStatus::Completed,
        Some("error") => AgentStatus::Error,
        Some("cancelled") => AgentStatus::Cancelled,
        _ => AgentStatus::Unknown,
    }
}

pub fn is_agent_finished(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Completed | AgentStatus::Error | AgentStatus::Cancelled)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusGlyph {
    Spinner,
    Half,
    Ring,
    Check,
    Alert,
    Dash,
    Cross,
    Question,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusTone {
    Working,
    Waiting,
    Idle,
    Done,
    Error,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusMeta {
    pub glyph: StatusGlyph,
    pub label_key: &'static str,
    pub tone: StatusTone,
}

const fn meta(glyph: StatusGlyph, label_key: &'static str, tone: StatusTone) -> StatusMeta {
    StatusMeta { glyph, label_key, tone }
}

const UNKNOWN_META: StatusMeta = meta(StatusGlyph::Question, "status.unknown", StatusTone::Idle);

pub fn status_meta(status: Option<&str>) -> StatusMeta {
    match status.unwrap_or("unknown") {
        "working" => meta(StatusGlyph::Spinner, "status.working", StatusTone::Working),
        "waiting" => meta(StatusGlyph::Half, "status.waiting", StatusTone::Waiting),
        "idle" => meta(StatusGlyph::Ring, "status.idle", StatusTone::Idle),
        "completed" => meta(StatusGlyph::Check, "status.completed", StatusTone::Done),
        "error" => meta(StatusGlyph::Alert, "status.error", StatusTone::Error),
        "cancelled" => meta(StatusGlyph::Cross, "status.cancelled", StatusTone::Stale),
        "stale" => meta(StatusGlyph::Dash, "status.stale", StatusTone::Stale),
        _ => UNKNOWN_META,
    }
}

pub fn is_quiet(status: &str) -> bool {
    matches!(status, "completed" | "cancelled" | "stale")
}
