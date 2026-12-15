use std::collections::{BTreeMap, BTreeSet};

use core_store::model::{ActivityEvent, ActivityKind};
use serde::Serialize;

use crate::entities::parse_ms;
use crate::remote::{ser_num, ser_opt_num};

pub const AWAY_MIN_MS: f64 = 2.0 * 60_000.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySummary {
    #[serde(serialize_with = "ser_num")]
    pub started: f64,
    #[serde(serialize_with = "ser_num")]
    pub ended: f64,
    #[serde(serialize_with = "ser_num")]
    pub compactions: f64,
    #[serde(serialize_with = "ser_num")]
    pub failed_agents: f64,
    #[serde(serialize_with = "ser_num")]
    pub completed_agents: f64,
    #[serde(serialize_with = "ser_num")]
    pub jobs_done: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AwaySummary {
    #[serde(serialize_with = "ser_num")]
    pub since: f64,
    #[serde(serialize_with = "ser_num")]
    pub until: f64,
    pub done: Vec<String>,
    pub waiting: Vec<String>,
    pub loops: Vec<String>,
    #[serde(serialize_with = "ser_opt_num")]
    pub limit_delta: Option<f64>,
    #[serde(flatten)]
    pub activity: ActivitySummary,
}

#[derive(Debug, Clone)]
pub struct AwayTerminal {
    pub id: String,
    pub status: String,
    pub status_since: Option<String>,
    pub live: bool,
}

pub struct BackInput<'a> {
    pub now: f64,
    pub still_away: bool,
    pub terminals: &'a [AwayTerminal],
    pub loops: &'a [String],
    pub limit_pct: Option<f64>,
    pub activity: &'a [ActivityEvent],
}

pub fn summarize_activity(items: &[ActivityEvent], since: f64) -> ActivitySummary {
    let mut out = ActivitySummary::default();
    for e in items {
        let at = parse_ms(&e.at);
        if !at.is_finite() || at < since {
            continue;
        }
        match e.kind {
            ActivityKind::TerminalStarted => out.started += 1.0,
            ActivityKind::TerminalEnded => out.ended += 1.0,
            ActivityKind::TerminalCompacted => out.compactions += 1.0,
            ActivityKind::AgentFailed => out.failed_agents += 1.0,
            ActivityKind::AgentCompleted => out.completed_agents += 1.0,
            ActivityKind::JobDone => out.jobs_done += 1.0,
            _ => {}
        }
    }
    out
}

#[derive(Debug, Default)]
pub struct AwayTracker {
    away_since: Option<f64>,
    limit_at_leave: Option<f64>,
    done: BTreeSet<String>,
    prev: BTreeMap<String, String>,
}

impl AwayTracker {
    pub fn away_since(&self) -> Option<f64> {
        self.away_since
    }

    pub fn leave(&mut self, now: f64, limit_pct: Option<f64>) {
        if self.away_since.is_some() {
            return;
        }
        self.away_since = Some(now);
        self.limit_at_leave = limit_pct;
        self.done.clear();
    }

    pub fn note_status(&mut self, id: &str, status: &str) {
        if self.away_since.is_some() && self.prev.get(id).is_some_and(|p| p == "working") && status == "idle" {
            self.done.insert(id.to_string());
        }
        self.prev.insert(id.to_string(), status.to_string());
    }

    pub fn back(&mut self, input: &BackInput<'_>) -> Option<AwaySummary> {
        let since = self.away_since?;
        if input.still_away {
            return None;
        }
        self.away_since = None;
        if input.now - since < AWAY_MIN_MS {
            return None;
        }
        let mut waiting: Vec<&AwayTerminal> = input.terminals.iter().filter(|t| t.live && t.status == "waiting").collect();
        waiting.sort_by(|a, b| crate::collate::locale_compare(a.status_since.as_deref().unwrap_or(""), b.status_since.as_deref().unwrap_or("")));
        let waiting: Vec<String> = waiting.into_iter().map(|t| t.id.clone()).collect();
        let done = self.done.iter().filter(|id| input.terminals.iter().any(|t| &t.id == *id) && !waiting.contains(id)).cloned().collect();
        let limit_delta = match (input.limit_pct, self.limit_at_leave) {
            (Some(p), Some(l)) if p >= l => Some((p - l).round()),
            _ => None,
        };
        let next = AwaySummary { since, until: input.now, done, waiting, loops: input.loops.to_vec(), limit_delta, activity: summarize_activity(input.activity, since) };
        let a = &next.activity;
        let quiet = next.done.is_empty()
            && next.waiting.is_empty()
            && next.loops.is_empty()
            && a.started == 0.0
            && a.ended == 0.0
            && a.compactions == 0.0
            && a.failed_agents == 0.0
            && a.jobs_done == 0.0
            && next.limit_delta.is_none_or(|d| d == 0.0);
        (!quiet).then_some(next)
    }
}
