use serde::{Deserialize, Serialize};

use super::num::{write_f64, write_opt_f64};

pub const COMPACT_STEP_TIMEOUT_MS: f64 = 10.0 * 60_000.0;
pub const COMPACT_SWEEP_MS: u64 = 15_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompactStep {
    Writing,
    Compact,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompactFlow {
    pub step: CompactStep,
    pub file: String,
    #[serde(serialize_with = "write_f64")]
    pub base: f64,
    pub worked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub at: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CompactState {
    Ready,
    Busy,
    Asking,
    Unlinked,
    Running,
}

impl CompactState {
    pub fn as_str(self) -> &'static str {
        match self {
            CompactState::Ready => "ready",
            CompactState::Busy => "busy",
            CompactState::Asking => "asking",
            CompactState::Unlinked => "unlinked",
            CompactState::Running => "running",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CompactAction {
    Check,
    Resume,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalStamp {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
}

impl LocalStamp {
    pub fn from_ms(utc_ms: i64, offset_min: i32) -> LocalStamp {
        let local = utc_ms + i64::from(offset_min) * 60_000;
        let (year, month, day) = crate::disk::time::civil_from_days(local.div_euclid(86_400_000));
        let rest = local.rem_euclid(86_400_000);
        LocalStamp { year, month, day, hour: rest / 3_600_000, minute: rest % 3_600_000 / 60_000 }
    }
}

pub fn handoff_file(cwd: &str, at: &LocalStamp) -> String {
    let b = cwd.as_bytes();
    let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    let sep = if drive || cwd.contains('\\') { "\\" } else { "/" };
    let stamp = format!("{:04}-{:02}-{:02}-{:02}{:02}", at.year, at.month, at.day, at.hour, at.minute);
    format!("{}{sep}.planning{sep}HANDOFF-{stamp}.md", cwd.trim_end_matches(['/', '\\']))
}

pub fn compact_state(status: Option<&str>, running: bool) -> CompactState {
    if running {
        return CompactState::Running;
    }
    match status {
        None | Some("stale") | Some("unknown") => CompactState::Unlinked,
        Some("idle") => CompactState::Ready,
        Some("waiting") => CompactState::Asking,
        Some(_) => CompactState::Busy,
    }
}

pub fn compact_tick(flow: &CompactFlow, status: Option<&str>, compactions: f64) -> (CompactFlow, Option<CompactAction>) {
    if compactions > flow.base {
        return (flow.clone(), Some(CompactAction::Resume));
    }
    if flow.step != CompactStep::Writing {
        return (flow.clone(), None);
    }
    match status {
        Some("working") | Some("waiting") => (CompactFlow { worked: true, ..flow.clone() }, None),
        Some("idle") if flow.worked => (CompactFlow { worked: false, ..flow.clone() }, Some(CompactAction::Check)),
        _ => (flow.clone(), None),
    }
}
