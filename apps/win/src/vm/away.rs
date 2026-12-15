use super::state::MonitorState;
use super::status::Status;
use super::tree::{session_status, session_title};
use jiff::Timestamp;
use std::collections::HashMap;

pub const AWAY_MIN_SECS: i64 = 120;
pub const AWAY_LIST_MAX: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwaySession {
    pub id: String,
    pub title: String,
    pub status: Status,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AwaySummary {
    pub minutes: i64,
    pub done: Vec<AwaySession>,
    pub waiting: Vec<AwaySession>,
    pub started: usize,
    pub ended: usize,
    pub agents_done: usize,
    pub agents_failed: usize,
}

impl AwaySummary {
    pub fn is_empty(&self) -> bool {
        self.done.is_empty() && self.waiting.is_empty() && self.started == 0 && self.ended == 0 && self.agents_done == 0 && self.agents_failed == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct AwayTracker {
    since: Option<Timestamp>,
    was: HashMap<String, Status>,
}

impl AwayTracker {
    pub fn is_away(&self) -> bool {
        self.since.is_some()
    }

    pub fn leave(&mut self, states: &[&MonitorState], now: Timestamp) {
        if self.since.is_some() {
            return;
        }
        self.since = Some(now);
        self.was = states.iter().flat_map(|s| s.terminals.iter()).map(|t| (t.id.clone(), session_status(t))).collect();
    }

    pub fn back(&mut self, states: &[&MonitorState], now: Timestamp) -> Option<AwaySummary> {
        let since = self.since.take()?;
        let was = std::mem::take(&mut self.was);
        let secs = now.as_second() - since.as_second();
        if secs < AWAY_MIN_SECS {
            return None;
        }
        let mut out = AwaySummary { minutes: secs / 60, ..Default::default() };
        for s in states {
            for t in &s.terminals {
                let now_status = session_status(t);
                let row = || AwaySession { id: t.id.clone(), title: session_title(t), status: now_status };
                if now_status.needs_owner() {
                    out.waiting.push(row());
                } else if was.get(&t.id) == Some(&Status::Working) && matches!(now_status, Status::Idle | Status::Done) {
                    out.done.push(row());
                }
            }
            for a in s.activity.iter().filter(|a| a.at.parse::<Timestamp>().is_ok_and(|at| at >= since)) {
                match a.kind.as_str() {
                    "terminal.started" => out.started += 1,
                    "terminal.ended" => out.ended += 1,
                    "agent.completed" => out.agents_done += 1,
                    "agent.failed" => out.agents_failed += 1,
                    _ => {}
                }
            }
        }
        out.done.truncate(AWAY_LIST_MAX);
        out.waiting.truncate(AWAY_LIST_MAX);
        (!out.is_empty()).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::{Activity, Event, Terminal};

    fn term(id: &str, status: &str) -> Terminal {
        Terminal { id: id.into(), title: id.into(), status: status.into(), ..Default::default() }
    }

    #[test]
    fn summary_only_after_two_minutes_with_changes() {
        let t0: Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
        let mut s = MonitorState::default();
        s.apply(Event::TerminalUpsert(term("a", "working")));
        s.apply(Event::TerminalUpsert(term("b", "working")));
        let mut tr = AwayTracker::default();
        tr.leave(&[&s], t0);
        assert!(tr.is_away());
        assert!(tr.back(&[&s], t0.checked_add(jiff::SignedDuration::from_secs(60)).expect("t")).is_none());
        tr.leave(&[&s], t0);
        s.apply(Event::TerminalUpsert(term("a", "idle")));
        s.apply(Event::TerminalUpsert(term("b", "waiting")));
        s.apply(Event::Activity(Activity { id: "x".into(), at: "2026-12-15T10:03:00Z".into(), kind: "agent.failed".into(), ..Default::default() }));
        s.apply(Event::Activity(Activity { id: "y".into(), at: "2026-12-15T09:00:00Z".into(), kind: "terminal.started".into(), ..Default::default() }));
        let sum = tr.back(&[&s], t0.checked_add(jiff::SignedDuration::from_secs(300)).expect("t")).expect("summary");
        assert_eq!(sum.minutes, 5);
        assert_eq!(sum.done.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["a"]);
        assert_eq!(sum.waiting.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["b"]);
        assert_eq!((sum.agents_failed, sum.started), (1, 0));
        assert!(!tr.is_away());
    }
}
