use crate::vm::channels::{Channels, bool_of, list_of, str_of};
use crate::vm::resume::parse_ms;
use crate::vm::status::Status;
use crate::vm::turn::{parse_files, turn_summary};
use core_vm::agent_tools::turn_review::{Checkpoint, latest_turn_pair};
use serde_json::json;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const HOVER_HOLD_MS: u64 = 150;
pub const ABSENT_TTL: Duration = Duration::from_secs(30);
pub const FAILED_TTL: Duration = Duration::from_secs(15);
pub const CACHE_MAX: usize = 64;
pub const AFTER_SLACK_MS: i64 = 2000;
pub const FETCH_DEADLINE: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TurnKey {
    pub machine: String,
    pub id: String,
    pub mark: String,
}

impl TurnKey {
    pub fn new(machine: &str, id: &str, mark: &str) -> TurnKey {
        TurnKey { machine: machine.to_owned(), id: id.to_owned(), mark: mark.to_owned() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnPair {
    pub root: String,
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastTurn {
    pub pair: TurnPair,
    pub files: usize,
    pub added: u64,
    pub removed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetch {
    Found(LastTurn),
    Absent,
    Failed,
}

pub fn eligible(local: bool, status: Status, cwd: &str) -> bool {
    local && status == Status::Idle && !cwd.trim().is_empty()
}

pub fn mark_of(status_since: Option<&str>, last_activity_at: Option<&str>) -> String {
    status_since.or(last_activity_at).unwrap_or_default().to_owned()
}

pub fn since_ms(mark: &str) -> Option<i64> {
    parse_ms(mark)
}

fn checkpoint_at(c: &Checkpoint) -> Option<i64> {
    let at = c.extra.get("at")?;
    at.as_i64().or_else(|| at.as_f64().map(|f| f as i64))
}

pub fn fetch_last_turn(ch: &dyn Channels, cwd: &str, terminal_id: &str, since_ms: Option<i64>) -> Fetch {
    let Ok(state) = ch.call("ccm:cp-state", &[json!(cwd)]) else { return Fetch::Failed };
    if !bool_of(&state, "ok") || !bool_of(&state, "on") {
        return Fetch::Absent;
    }
    let Some(root) = str_of(&state, "root") else { return Fetch::Absent };
    let list: Vec<Checkpoint> = list_of(&state, "list").iter().filter_map(|c| serde_json::from_value(c.clone()).ok()).collect();
    let Some(pair) = latest_turn_pair(&list, terminal_id) else { return Fetch::Absent };
    let (Some(since), Some(at)) = (since_ms, checkpoint_at(&pair.after)) else { return Fetch::Absent };
    if at + AFTER_SLACK_MS < since {
        return Fetch::Absent;
    }
    let Ok(diff) = ch.call("ccm:cp-diff", &[json!({ "root": root, "id": pair.before.id, "to": pair.after.id })]) else { return Fetch::Failed };
    if !bool_of(&diff, "ok") {
        return Fetch::Failed;
    }
    match turn_summary(&parse_files(&diff)) {
        Some(s) => {
            Fetch::Found(LastTurn { pair: TurnPair { root: root.to_owned(), before: pair.before.id, after: pair.after.id }, files: s.files, added: s.added, removed: s.removed })
        }
        None => Fetch::Absent,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Slot {
    Found(LastTurn),
    Absent(Instant),
    Failed(Instant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peek<'a> {
    Pending,
    Absent,
    Found(&'a LastTurn),
}

#[derive(Default)]
pub struct TurnLoader {
    cache: HashMap<TurnKey, Slot>,
    inflight: Option<(TurnKey, u64)>,
    seq: u64,
}

impl TurnLoader {
    pub fn peek(&self, key: &TurnKey) -> Peek<'_> {
        match self.cache.get(key) {
            Some(Slot::Found(t)) => Peek::Found(t),
            Some(Slot::Absent(_) | Slot::Failed(_)) => Peek::Absent,
            None => Peek::Pending,
        }
    }

    pub fn wants(&self, key: &TurnKey, now: Instant) -> bool {
        let stale = match self.cache.get(key) {
            None => true,
            Some(Slot::Found(_)) => false,
            Some(Slot::Absent(at)) => now.duration_since(*at) >= ABSENT_TTL,
            Some(Slot::Failed(at)) => now.duration_since(*at) >= FAILED_TTL,
        };
        stale && self.inflight.as_ref().is_none_or(|(k, _)| k != key)
    }

    pub fn expire(&mut self, seq: u64, now: Instant) -> bool {
        match self.inflight.take() {
            Some((key, cur)) if cur == seq => {
                self.cache.insert(key, Slot::Failed(now));
                true
            }
            other => {
                self.inflight = other;
                false
            }
        }
    }

    pub fn begin(&mut self, key: TurnKey, now: Instant) -> Option<u64> {
        if self.inflight.is_some() || !self.wants(&key, now) {
            return None;
        }
        self.seq += 1;
        self.inflight = Some((key, self.seq));
        Some(self.seq)
    }

    pub fn finish(&mut self, seq: u64, fetch: Fetch, now: Instant) -> bool {
        let Some((key, cur)) = self.inflight.take() else { return false };
        if cur != seq {
            self.inflight = Some((key, cur));
            return false;
        }
        if self.cache.len() >= CACHE_MAX {
            self.cache.retain(|_, s| matches!(s, Slot::Found(_)));
            if self.cache.len() >= CACHE_MAX {
                self.cache.clear();
            }
        }
        let slot = match fetch {
            Fetch::Found(t) => Slot::Found(t),
            Fetch::Absent => Slot::Absent(now),
            Fetch::Failed => Slot::Failed(now),
        };
        self.cache.insert(key, slot);
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reveal {
    Normal,
    Branch(String),
    Turn { branch: Option<String>, turn: LastTurn },
}

pub fn reveal_of(branch: Option<&str>, applies: bool, peek: Peek<'_>) -> Reveal {
    let branch = branch.map(str::trim).filter(|b| !b.is_empty()).map(str::to_owned);
    match (applies, peek) {
        (true, Peek::Found(t)) => Reveal::Turn { branch, turn: t.clone() },
        (true, Peek::Pending) => Reveal::Normal,
        _ => branch.map_or(Reveal::Normal, Reveal::Branch),
    }
}

#[cfg(test)]
mod tests;
