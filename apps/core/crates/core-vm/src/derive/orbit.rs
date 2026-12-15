use core_store::model::{AgentRole, AgentStatus};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::remote::ser_num;

pub const ORBIT_MAX_DOTS: usize = 5;
pub const METER_WARN_AT: f64 = 0.8;
pub const TURN_TOP: usize = 3;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubLike {
    pub id: String,
    pub role: AgentRole,
    pub status: AgentStatus,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub current_tool: Option<String>,
    #[serde(default)]
    pub current_tool_started_at: Option<String>,
    #[serde(default)]
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OrbitEntry {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub tool: Option<String>,
    pub since: Option<String>,
    pub status: AgentStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OrbitDot {
    pub id: String,
    pub status: AgentStatus,
    #[serde(serialize_with = "ser_num")]
    pub angle: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OrbitTone {
    Working,
    Waiting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MeterTone {
    Ok,
    Warn,
    Over,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MeterState {
    #[serde(serialize_with = "ser_num")]
    pub ratio: f64,
    #[serde(serialize_with = "ser_num")]
    pub fill: f64,
    #[serde(serialize_with = "ser_num")]
    pub now: f64,
    #[serde(serialize_with = "ser_num")]
    pub max: f64,
    pub tone: MeterTone,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnSummary {
    #[serde(serialize_with = "ser_num")]
    pub files: f64,
    #[serde(serialize_with = "ser_num")]
    pub added: f64,
    #[serde(serialize_with = "ser_num")]
    pub removed: f64,
    pub top: Vec<Value>,
    #[serde(serialize_with = "ser_num")]
    pub more: f64,
}

fn is_live(a: &SubLike) -> bool {
    a.role == AgentRole::Subagent && matches!(a.status, AgentStatus::Working | AgentStatus::Waiting)
}

pub fn live_subagents(agents: &[SubLike]) -> Vec<&SubLike> {
    agents.iter().filter(|a| is_live(a)).collect()
}

pub fn orbit_entries(agents: &[SubLike]) -> Vec<OrbitEntry> {
    live_subagents(agents)
        .into_iter()
        .map(|a| {
            let tool = a.current_tool.clone();
            let since = if tool.is_some() { a.current_tool_started_at.clone().or_else(|| a.started_at.clone()) } else { a.started_at.clone() };
            OrbitEntry { id: a.id.clone(), name: a.name.clone().unwrap_or_default(), kind: a.kind.clone().unwrap_or_default(), tool, since, status: a.status }
        })
        .collect()
}

pub fn orbit_dots(entries: &[(String, AgentStatus)]) -> Vec<OrbitDot> {
    let shown = &entries[..entries.len().min(ORBIT_MAX_DOTS)];
    shown
        .iter()
        .enumerate()
        .map(|(i, (id, status))| OrbitDot { id: id.clone(), status: *status, angle: (360.0 / shown.len() as f64 * i as f64 + 0.5).floor() })
        .collect()
}

pub fn orbit_tone(statuses: &[AgentStatus]) -> OrbitTone {
    if statuses.contains(&AgentStatus::Working) {
        OrbitTone::Working
    } else {
        OrbitTone::Waiting
    }
}

pub fn meter_state(tokens: Option<f64>, limit: Option<f64>) -> Option<MeterState> {
    let (tokens, limit) = (tokens?, limit?);
    if !tokens.is_finite() || !limit.is_finite() || tokens <= 0.0 || limit <= 0.0 {
        return None;
    }
    let ratio = tokens / limit;
    let tone = if ratio > 1.0 {
        MeterTone::Over
    } else if ratio >= METER_WARN_AT {
        MeterTone::Warn
    } else {
        MeterTone::Ok
    };
    Some(MeterState { ratio, fill: ratio.min(1.0), now: (tokens + 0.5).floor(), max: (limit + 0.5).floor(), tone })
}

pub fn turn_summary(files: &[Value]) -> Option<TurnSummary> {
    if files.is_empty() {
        return None;
    }
    let sum = |k: &str| files.iter().map(|f| f.get(k).and_then(Value::as_f64).unwrap_or(0.0)).sum::<f64>();
    let top: Vec<Value> = files.iter().take(TURN_TOP).cloned().collect();
    Some(TurnSummary { files: files.len() as f64, added: sum("added"), removed: sum("removed"), more: (files.len() - top.len()) as f64, top })
}

#[derive(Debug, Clone, Deserialize)]
pub struct TurnCandidate {
    pub id: String,
    pub at: f64,
    pub label: String,
}

pub fn newest_turn_after(list: &[TurnCandidate], since_ms: f64, grace_ms: f64) -> Option<&TurnCandidate> {
    if since_ms <= 0.0 {
        return None;
    }
    list.iter().find(|c| c.label.starts_with("after:") && c.at >= since_ms - grace_ms)
}
