use super::run_dto::{BuildError, RunEvent, RunSession};
use core_vm::editor::problems::{Problem, ProblemRun};
use std::collections::VecDeque;
use std::sync::Arc;
use term_core::problems::{SCAN_MAX_LINES, SCAN_MAX_PROBLEMS, parse_terminal_problems};

pub const SLOT_MAX: usize = 20;
pub const LINE_MAX: usize = 2000;

struct Slot {
    session: String,
    config: String,
    cwd: String,
    device: Option<String>,
    state: String,
    ended: bool,
    drained: bool,
    label: String,
    started_at: f64,
    scans: bool,
    parsed: Vec<Problem>,
    scanned: Vec<Problem>,
    lines: VecDeque<Arc<str>>,
}

impl Slot {
    fn has_problems(&self) -> bool {
        !self.parsed.is_empty() || !self.scanned.is_empty()
    }

    fn moved_to(&mut self, s: &RunSession) -> Change {
        let reloading = s.state == "reloading" && self.state != "reloading";
        self.state.clone_from(&s.state);
        if reloading {
            let had = self.has_problems();
            self.parsed.clear();
            self.scanned.clear();
            self.lines.clear();
            return if had { Change::Runs } else { Change::None };
        }
        let ending = s.ended_at.is_some() && !self.ended;
        self.ended = s.ended_at.is_some();
        if ending && self.scans && !self.lines.is_empty() { Change::Scan(self.session.clone()) } else { Change::None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    None,
    Runs,
    Scan(String),
}

#[derive(Default)]
pub struct RunProblems {
    slots: Vec<Slot>,
}

fn parsed(e: &BuildError) -> Problem {
    Problem { file: e.file.clone(), line: f64::from(e.line), col: f64::from(e.col), message: e.message.clone(), severity: e.severity.clone() }
}

fn clipped(text: &str) -> Arc<str> {
    Arc::from(&text[..text.floor_char_boundary(LINE_MAX)])
}

pub struct ScanInput {
    pub lines: Vec<Arc<str>>,
    pub cwd: String,
    pub merge: bool,
}

pub fn scan_lines(lines: &[Arc<str>], cwd: &str) -> Vec<Problem> {
    let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    parse_terminal_problems(&lines, Some(cwd))
        .errors
        .into_iter()
        .map(|p| Problem { file: p.file, line: p.line as f64, col: p.col as f64, message: p.message, severity: p.severity.as_str().to_owned() })
        .collect()
}

impl RunProblems {
    pub fn apply(&mut self, e: &RunEvent) -> Change {
        match e {
            RunEvent::Session(s) => self.session(s),
            RunEvent::Error { session_id, error } => {
                let Some(slot) = self.slot(session_id) else { return Change::None };
                let p = parsed(error);
                if p.file.is_empty() || p.line < 1.0 || slot.parsed.len() >= SCAN_MAX_PROBLEMS || slot.parsed.contains(&p) {
                    return Change::None;
                }
                slot.parsed.push(p);
                Change::Runs
            }
            RunEvent::Log { session_id, lines } => {
                let Some(slot) = self.slot(session_id).filter(|s| s.scans) else { return Change::None };
                slot.lines.extend(lines.iter().map(|l| clipped(&l.text)));
                let over = slot.lines.len().saturating_sub(SCAN_MAX_LINES);
                slot.lines.drain(..over);
                Change::Scan(session_id.clone())
            }
            _ => Change::None,
        }
    }

    fn slot(&mut self, session: &str) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|s| s.session == session)
    }

    fn session(&mut self, s: &RunSession) -> Change {
        if let Some(slot) = self.slot(&s.id) {
            return slot.moved_to(s);
        }
        let mut cleared = false;
        if let Some(at) = self.slots.iter().position(|o| o.cwd == s.cwd && o.config == s.config_id && o.device == s.device_id) {
            if self.slots[at].started_at > s.started_at {
                return Change::None;
            }
            cleared = self.slots.remove(at).has_problems();
        }
        self.slots.push(Slot {
            session: s.id.clone(),
            config: s.config_id.clone(),
            cwd: s.cwd.clone(),
            device: s.device_id.clone(),
            state: s.state.clone(),
            ended: s.ended_at.is_some(),
            drained: false,
            label: s.config_name.clone(),
            started_at: s.started_at,
            scans: !matches!(s.run_type.as_str(), "flutter" | "android"),
            parsed: Vec::new(),
            scanned: Vec::new(),
            lines: VecDeque::new(),
        });
        if self.slots.len() > SLOT_MAX {
            cleared |= self.slots.remove(0).has_problems();
        }
        if cleared { Change::Runs } else { Change::None }
    }

    pub fn scan_input(&mut self, session: &str) -> Option<ScanInput> {
        let s = self.slot(session)?;
        let merge = s.drained;
        let lines = if s.ended {
            s.drained = true;
            std::mem::take(&mut s.lines).into()
        } else {
            s.lines.iter().cloned().collect()
        };
        Some(ScanInput { lines, cwd: s.cwd.clone(), merge })
    }

    pub fn set_scanned(&mut self, session: &str, mut found: Vec<Problem>, merge: bool) -> bool {
        let Some(s) = self.slot(session) else { return false };
        if merge {
            let fresh: Vec<Problem> = found.into_iter().filter(|p| !s.scanned.contains(p)).collect();
            found = s.scanned.iter().cloned().chain(fresh).take(SCAN_MAX_PROBLEMS).collect();
        }
        if s.scanned == found {
            return false;
        }
        s.scanned = found;
        true
    }

    pub fn clear_problems(&mut self, keep: impl Fn(&str) -> bool) -> bool {
        let mut changed = false;
        for s in &mut self.slots {
            let before = s.parsed.len() + s.scanned.len();
            s.parsed.retain(|p| keep(&p.file));
            s.scanned.retain(|p| keep(&p.file));
            if before != s.parsed.len() + s.scanned.len() {
                s.lines.clear();
                changed = true;
            }
        }
        changed
    }

    pub fn buffered(&self, session: &str) -> usize {
        self.slots.iter().find(|s| s.session == session).map_or(0, |s| s.lines.len())
    }

    pub fn runs(&self) -> Vec<ProblemRun> {
        self.slots
            .iter()
            .filter(|s| s.has_problems())
            .map(|s| {
                let mut errors = s.parsed.clone();
                errors.extend(s.scanned.iter().filter(|p| !s.parsed.iter().any(|q| q.file == p.file && q.line == p.line && q.col == p.col)).cloned());
                ProblemRun { label: s.label.clone(), at: s.started_at, errors }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::run_dto::parse_run_event;
    use serde_json::{Value, json};

    fn ev(v: Value) -> RunEvent {
        parse_run_event(&v).expect("event")
    }

    fn session(id: &str, config: &str, kind: &str, at: f64) -> RunEvent {
        ev(json!({"type": "session", "session": {"id": id, "configId": config, "configName": config, "type": kind, "cwd": "/r", "startedAt": at, "state": "building"}}))
    }

    fn error(id: &str, file: &str, line: u32) -> RunEvent {
        ev(json!({"type": "error", "sessionId": id, "error": {"file": file, "line": line, "col": 1, "message": "bad", "severity": "error"}}))
    }

    fn files(m: &RunProblems) -> Vec<String> {
        m.runs().into_iter().flat_map(|r| r.errors).map(|p| format!("{}:{}", p.file, p.line)).collect()
    }

    #[test]
    fn a_new_run_drops_only_its_own_previous_results() {
        let mut m = RunProblems::default();
        m.apply(&session("1", "debug", "android", 1.0));
        m.apply(&session("2", "other", "android", 2.0));
        assert_eq!(m.apply(&error("1", "/r/a.kt", 1)), Change::Runs);
        m.apply(&error("2", "/r/b.kt", 2));
        assert_eq!(m.apply(&error("2", "/r/b.kt", 2)), Change::None);
        assert_eq!(m.apply(&session("3", "debug", "android", 3.0)), Change::Runs);
        assert_eq!(files(&m), ["/r/b.kt:2"]);
        assert_eq!(m.apply(&error("1", "/r/a.kt", 1)), Change::None);
        assert_eq!(m.apply(&session("1", "debug", "android", 1.0)), Change::None);
        assert_eq!(files(&m), ["/r/b.kt:2"]);
    }

    #[test]
    fn only_custom_runs_scan_their_log_and_keep_the_last_lines() {
        let mut m = RunProblems::default();
        let log = |id: &str, text: &str| ev(json!({"type": "log", "sessionId": id, "lines": [{"stream": "stdout", "text": text}]}));
        m.apply(&session("a", "app", "flutter", 1.0));
        m.apply(&session("c", "tsc", "custom", 2.0));
        assert_eq!(m.apply(&log("a", "x")), Change::None);
        assert_eq!(m.apply(&log("c", "src/a.ts(3,5): error TS1: nope")), Change::Scan("c".into()));
        let ScanInput { lines, cwd, .. } = m.scan_input("c").unwrap();
        assert!(m.set_scanned("c", scan_lines(&lines, &cwd), false));
        assert!(!m.set_scanned("c", scan_lines(&lines, &cwd), false));
        assert_eq!(files(&m), ["/r/src/a.ts:3"]);
        for _ in 0..SCAN_MAX_LINES {
            m.apply(&log("c", "ok"));
        }
        let ScanInput { lines, cwd, .. } = m.scan_input("c").unwrap();
        assert_eq!(lines.len(), SCAN_MAX_LINES);
        assert!(m.set_scanned("c", scan_lines(&lines, &cwd), false));
        assert!(m.runs().is_empty());
        assert!(!m.set_scanned("gone", Vec::new(), false));
    }

    fn session_on(id: &str, device: &str, state: &str, ended: Option<f64>, at: f64) -> RunEvent {
        ev(json!({"type": "session", "session": {"id": id, "configId": "app", "configName": "app", "type": "custom", "cwd": "/r", "deviceId": device, "startedAt": at, "endedAt": ended, "state": state}}))
    }

    #[test]
    fn a_hot_reload_drops_the_old_errors_and_devices_keep_their_own_slot() {
        let mut m = RunProblems::default();
        m.apply(&session_on("a", "d1", "running", None, 1.0));
        m.apply(&session_on("b", "d2", "running", None, 2.0));
        m.apply(&error("a", "/r/a.ts", 1));
        m.apply(&error("b", "/r/b.ts", 2));
        assert_eq!(files(&m), ["/r/a.ts:1", "/r/b.ts:2"]);
        assert_eq!(m.apply(&session_on("a", "d1", "reloading", None, 1.0)), Change::Runs);
        assert_eq!(files(&m), ["/r/b.ts:2"]);
        assert_eq!(m.apply(&session_on("a", "d1", "running", None, 1.0)), Change::None);
        assert_eq!(m.apply(&error("a", "/r/a.ts", 1)), Change::Runs);
    }

    #[test]
    fn long_lines_are_clipped_and_a_finished_run_keeps_no_log() {
        let mut m = RunProblems::default();
        let log = |text: String| ev(json!({"type": "log", "sessionId": "c", "lines": [{"stream": "stdout", "text": text}]}));
        m.apply(&session_on("c", "d", "running", None, 1.0));
        m.apply(&log("é".repeat(LINE_MAX)));
        m.apply(&log("src/a.ts(3,5): error TS1: nope".to_owned()));
        assert_eq!(m.apply(&session_on("c", "d", "exited", Some(2.0), 1.0)), Change::Scan("c".into()));
        let input = m.scan_input("c").unwrap();
        assert!(input.lines[0].len() <= LINE_MAX);
        assert!(!input.merge);
        assert!(m.set_scanned("c", scan_lines(&input.lines, &input.cwd), input.merge));
        assert_eq!(m.buffered("c"), 0);
        m.apply(&log("src/b.ts(4,1): error TS1: late".to_owned()));
        let late = m.scan_input("c").unwrap();
        assert!(late.merge);
        assert!(m.set_scanned("c", scan_lines(&late.lines, &late.cwd), late.merge));
        assert_eq!(files(&m), ["/r/src/a.ts:3", "/r/src/b.ts:4"]);
    }
}
