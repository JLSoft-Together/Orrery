use super::run_dto::{RunEvent, RunPhase, RunSession, RunState, run_step};
use std::collections::{BTreeMap, VecDeque};

pub use super::run_crash::{CrashBlock, CrashGroup, CrashKind, crash_blocks, group_crashes};
pub use super::run_crash_parse::CrashFrame;

#[derive(Clone, Debug, Default)]
pub struct LogRing {
    cap: usize,
    lines: VecDeque<String>,
    partial: String,
    dropped: u64,
}

impl LogRing {
    pub fn new(cap: usize) -> Self {
        LogRing { cap: cap.max(1), ..Default::default() }
    }

    fn push_line(&mut self, line: String) {
        if self.lines.len() >= self.cap {
            self.lines.pop_front();
            self.dropped += 1;
        }
        self.lines.push_back(line);
    }

    pub fn push_chunk(&mut self, chunk: &str) {
        self.partial.push_str(chunk);
        while let Some(i) = self.partial.find('\n') {
            let rest = self.partial.split_off(i + 1);
            let mut line = std::mem::replace(&mut self.partial, rest);
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
            self.push_line(line);
        }
    }

    pub fn flush_partial(&mut self) {
        if !self.partial.is_empty() {
            let p = std::mem::take(&mut self.partial);
            self.push_line(p);
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.partial.clear();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunTracker {
    pub sessions: BTreeMap<String, RunSession>,
}

impl RunTracker {
    pub fn apply(&mut self, e: &RunEvent) {
        if let RunEvent::Session(s) = e {
            self.sessions.insert(s.id.clone(), (**s).clone());
        }
    }

    pub fn current(&self) -> Option<&RunSession> {
        self.sessions.values().max_by(|a, b| a.started_at.total_cmp(&b.started_at))
    }

    pub fn phase(&self) -> RunPhase {
        self.current().and_then(|s| RunState::parse(&s.state)).map_or(RunPhase::Idle, RunState::phase)
    }

    pub fn progress(&self) -> Option<f32> {
        let s = self.current()?;
        let st = RunState::parse(&s.state)?;
        match run_step(&s.run_type, st) {
            Some((n, t)) => Some(n as f32 / t as f32),
            None if st == RunState::Running => Some(1.0),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, state: &str, t: &str, at: f64) -> RunEvent {
        RunEvent::Session(Box::new(RunSession { id: id.into(), state: state.into(), run_type: t.into(), started_at: at, ..Default::default() }))
    }

    #[test]
    fn ring_joins_chunks_split_mid_line_and_caps() {
        let mut r = LogRing::new(3);
        r.push_chunk("one\ntw");
        r.push_chunk("o\r\nthree\nfour\nfi");
        assert_eq!(r.lines().collect::<Vec<_>>(), vec!["two", "three", "four"]);
        assert_eq!(r.dropped(), 1);
        r.flush_partial();
        assert_eq!(r.lines().collect::<Vec<_>>(), vec!["three", "four", "fi"]);
        assert_eq!((r.len(), r.dropped()), (3, 2));
        r.clear();
        assert!(r.is_empty());
        assert_eq!(r.dropped(), 2);
    }

    #[test]
    fn tracker_follows_newest_session() {
        let mut t = RunTracker::default();
        assert_eq!((t.phase(), t.progress()), (RunPhase::Idle, None));
        t.apply(&session("a", "building", "android", 1.0));
        assert_eq!((t.phase(), t.progress()), (RunPhase::Building, Some(1.0 / 3.0)));
        t.apply(&session("a", "installing", "android", 1.0));
        assert_eq!((t.phase(), t.progress()), (RunPhase::Installing, Some(2.0 / 3.0)));
        t.apply(&session("a", "running", "android", 1.0));
        assert_eq!((t.phase(), t.progress()), (RunPhase::Running, Some(1.0)));
        t.apply(&session("b", "failed", "flutter", 2.0));
        assert_eq!((t.phase(), t.progress()), (RunPhase::Failed, None));
        t.apply(&RunEvent::Devices(Vec::new()));
        assert_eq!(t.sessions.len(), 2);
    }
}
