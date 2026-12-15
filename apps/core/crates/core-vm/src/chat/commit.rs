use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::{count, text};
use super::target::ChatTarget;

pub const COMMIT_BATCH: usize = 60;
pub const COMMIT_WAIT_MS: u64 = 250;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommitChip {
    pub agent: String,
    pub session: String,
    pub label: String,
    pub cwd: String,
    pub turn: u64,
    pub score: f64,
    pub strong: bool,
    pub prompt: String,
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommitSessions {
    pub chips: Vec<CommitChip>,
    pub more: u64,
}

fn non_neg(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|n| n.is_finite() && *n >= 0.0)
}

fn str_of(v: Option<&Value>, max: usize) -> Option<String> {
    text(v, max).filter(|s| !s.is_empty())
}

fn parse_chip(raw: &Value) -> Option<CommitChip> {
    let o = raw.as_object()?;
    let agent = o.get("agent").and_then(Value::as_str).filter(|a| *a == "claude" || *a == "codex")?.to_string();
    let session = str_of(o.get("session"), 100)?;
    let turn = non_neg(o.get("turn"))?;
    let score = non_neg(o.get("score"))?;
    Some(CommitChip {
        agent,
        session,
        label: str_of(o.get("label"), 40).unwrap_or_default(),
        cwd: str_of(o.get("cwd"), 1024).unwrap_or_default(),
        turn: turn.floor() as u64,
        score: score.min(1.0),
        strong: o.get("strong") == Some(&Value::Bool(true)),
        prompt: str_of(o.get("prompt"), 120).unwrap_or_default(),
        at: non_neg(o.get("at")).unwrap_or(0.0),
    })
}

pub fn parse_commit_sessions(raw: &Value) -> Option<BTreeMap<String, CommitSessions>> {
    let o = raw.as_object()?;
    if o.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let commits = o.get("commits")?.as_object()?;
    let mut out = BTreeMap::new();
    for (hash, v) in commits {
        let Some(chips) = v.as_object().and_then(|v| v.get("chips")).and_then(Value::as_array) else { continue };
        let chips: Vec<CommitChip> = chips.iter().filter_map(parse_chip).take(2).collect();
        if !chips.is_empty() {
            out.insert(hash.to_lowercase(), CommitSessions { chips, more: count(v.get("more")).unwrap_or(0) });
        }
    }
    Some(out)
}

pub fn chip_target(chip: &CommitChip) -> ChatTarget {
    ChatTarget { key: format!("commit-chat:{}:{}", chip.agent, chip.session), agent: chip.agent.clone(), session: chip.session.clone(), cwd: chip.cwd.clone() }
}

pub fn chip_percent(chip: &CommitChip) -> i64 {
    (chip.score * 100.0).round() as i64
}

#[derive(Debug, Clone, Default)]
pub struct CommitQueue {
    asked: std::collections::BTreeSet<String>,
    queue: Vec<(String, f64)>,
}

impl CommitQueue {
    pub fn want(&mut self, commits: &[(String, f64)]) -> bool {
        for (hash, time) in commits {
            let hash = hash.to_lowercase();
            if self.asked.insert(hash.clone()) {
                self.queue.push((hash, *time));
            }
        }
        !self.queue.is_empty()
    }

    pub fn next_batch(&mut self) -> Vec<(String, f64)> {
        let n = self.queue.len().min(COMMIT_BATCH);
        self.queue.drain(..n).collect()
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    pub fn reset(&mut self) {
        self.asked.clear();
        self.queue.clear();
    }
}
