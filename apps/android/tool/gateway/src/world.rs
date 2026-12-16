use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::data;
use crate::role::Role;

pub const ROOT: &str = "/work/demo";
pub const DEFAULT_RULES: [&str; 6] = [
    r"\bgit\s+push\b.*\s(?:-f|--force)(?:\s|$)",
    r"\breset\s+--hard\b",
    r"\brm\s+-[a-z]*(?:rf|fr)[a-z]*(?:\s|$)",
    r"\bgit\s+clean\s+-[a-z]*f",
    r"\bdrop\s+(?:table|database)\b",
    r"\bgit\s+branch\s+-d\b",
];
pub const TINY_JPEG: &[u8] = &[
    0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
];

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn iso(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[derive(Clone)]
pub struct PaneState {
    pub key: &'static str,
    pub tab: usize,
    pub title: &'static str,
    pub agent: Option<&'static str>,
    pub rail: String,
    pub reason: Option<String>,
    pub since: u64,
    pub question: Option<String>,
    pub menu: Option<Value>,
    pub snoozed: bool,
    pub file: Option<&'static str>,
    pub peer: Option<&'static str>,
}

impl PaneState {
    pub fn terminal(&self) -> String {
        format!("t{}", &self.key[4..])
    }

    pub fn asked(&self) -> bool {
        self.rail == "asked"
    }
}

pub struct Checklist {
    pub items: Vec<(String, String, bool, bool)>,
    pub script: String,
    pub run_at: Option<u64>,
    pub last: String,
}

pub struct World {
    pub role: Role,
    pub rev: u64,
    pub seq: u64,
    pub rules: Vec<String>,
    pub caps: Vec<String>,
    pub panes: Vec<PaneState>,
    pub prompts: Vec<Value>,
    pub next_prompt: u32,
    pub checklists: HashMap<String, Checklist>,
    pub uploads: HashMap<String, (String, Vec<u8>, u64)>,
    pub jpeg: Vec<u8>,
    pub clipboard: Vec<String>,
    pub sinks: Vec<(u64, Sender<Value>)>,
    pub next_sink: u64,
    pub log: Vec<String>,
    pub staged: Vec<String>,
    pub commits: Vec<(String, String)>,
    pub branches: Vec<String>,
    pub delayed: Vec<(u64, Value)>,
    pub runs: Vec<Value>,
    pub run_lines: Vec<Value>,
    pub fs_touched: Vec<String>,
}

fn menu(sig: &str, kind: &str, question: &str, labels: &[&str], other_last: bool) -> Value {
    let items: Vec<Value> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let mut item = json!({"index": i + 1, "label": label});
            if i == 0 {
                item["selected"] = json!(true);
            }
            if other_last && i + 1 == labels.len() {
                item["other"] = json!(true);
            }
            item
        })
        .collect();
    json!({"sig": sig, "kind": kind, "agent": "claude", "question": question, "items": items, "numbered": true, "confident": true, "since": now_ms() - 240_000})
}

fn pane(key: &'static str, tab: usize, title: &'static str, agent: Option<&'static str>, rail: &str) -> PaneState {
    PaneState {
        key,
        tab,
        title,
        agent,
        rail: rail.into(),
        reason: None,
        since: now_ms(),
        question: None,
        menu: None,
        snoozed: false,
        file: None,
        peer: None,
    }
}

pub fn scenario() -> Vec<PaneState> {
    let now = now_ms();
    let mut p1 = pane("pane1", 0, "claude", Some("claude"), "idle");
    p1.since = now - 600_000;
    let mut p2 = pane("pane2", 0, "codex", Some("codex"), "asked");
    p2.reason = Some("permission".into());
    p2.since = now - 240_000;
    p2.question = Some("Run cargo test in /work/demo?".into());
    p2.menu = Some(menu("perm0001", "permission", "Run cargo test in /work/demo?", &["Yes, proceed", "Yes, and do not ask again", "No, tell Claude what to do"], false));
    let mut p3 = pane("pane3", 1, "claude api", Some("claude"), "asked");
    p3.reason = Some("question".into());
    p3.since = now - 900_000;
    p3.question = Some("Which database should the API use?".into());
    p3.menu = Some(menu("ask00002", "ask", "Which database should the API use?", &["Postgres", "SQLite", "Type something else"], true));
    let p4 = pane("pane4", 1, "shell", None, "idle");
    let mut p5 = pane("pane5", 1, "claude lib", Some("claude"), "working");
    p5.reason = Some("clash".into());
    p5.since = now - 120_000;
    p5.file = Some("lib/main.dart");
    p5.peer = Some("claude api");
    let mut p6 = pane("pane6", 1, "claude build", Some("claude"), "failed");
    p6.reason = Some("failed".into());
    p6.since = now - 1_800_000;
    let mut p7 = pane("pane7", 0, "claude docs", Some("claude"), "done");
    p7.reason = Some("done".into());
    p7.since = now - 3_600_000;
    vec![p1, p2, p3, p4, p5, p6, p7]
}

impl World {
    pub fn new(role: Role, jpeg: Vec<u8>) -> World {
        World {
            role,
            rev: 1,
            seq: 1,
            rules: DEFAULT_RULES.iter().map(|r| (*r).to_owned()).collect(),
            caps: ["queue", "prompts", "qadev", "fsput", "clip", "checklist"].iter().map(|c| (*c).to_owned()).collect(),
            panes: scenario(),
            prompts: vec![
                json!({"id": "p1", "title": "Run tests", "body": "Run the test suite and fix failures", "scope": "all"}),
                json!({"id": "p2", "title": "Explain diff", "body": "Explain the uncommitted diff in {{branch}}", "scope": ROOT, "local": true}),
                json!({"id": "q1", "title": "git status", "body": "git status", "scope": "all", "kind": "command"}),
                json!({"id": "q2", "title": "checkout", "body": "git checkout {branch}", "scope": "all", "kind": "command"}),
                json!({"id": "q3", "title": "open file", "body": "cat {file}", "scope": "all", "kind": "command"}),
            ],
            next_prompt: 3,
            checklists: HashMap::new(),
            uploads: HashMap::new(),
            jpeg,
            clipboard: Vec::new(),
            fs_touched: Vec::new(),
            sinks: Vec::new(),
            next_sink: 1,
            log: Vec::new(),
            staged: vec!["lib/util.dart".into()],
            commits: vec![
                ("a1b2c3d4e5f6071829".into(), "Add login screen".into()),
                ("b2c3d4e5f607182930".into(), "Fix crash on resume".into()),
                ("c3d4e5f60718293041".into(), "Initial commit".into()),
            ],
            branches: vec!["main".into(), "feature/auth".into()],
            delayed: Vec::new(),
            runs: Vec::new(),
            run_lines: Vec::new(),
        }
    }

    pub fn add_sink(&mut self, tx: Sender<Value>) -> u64 {
        let id = self.next_sink;
        self.next_sink += 1;
        self.sinks.push((id, tx));
        id
    }

    pub fn drop_sink(&mut self, id: u64) {
        self.sinks.retain(|(sink, _)| *sink != id);
    }

    pub fn broadcast(&mut self, value: Value) {
        self.sinks.retain(|(_, tx)| tx.send(value.clone()).is_ok());
    }

    pub fn tick(&mut self) {
        let now = now_ms();
        let due: Vec<Value> = self.delayed.iter().filter(|(at, _)| *at <= now).map(|(_, v)| v.clone()).collect();
        self.delayed.retain(|(at, _)| *at > now);
        for event in due {
            self.apply_event(&event);
            self.broadcast(event);
        }
    }

    fn apply_event(&mut self, event: &Value) {
        let body = &event["event"];
        if body["type"] == "session" {
            let id = body["session"]["id"].clone();
            if let Some(run) = self.runs.iter_mut().find(|r| r["id"] == id) {
                *run = body["session"].clone();
            }
        }
    }

    pub fn push_workspace(&mut self) {
        self.rev += 1;
        let snapshot = data::workspace(self);
        self.broadcast(snapshot);
    }

    pub fn push_dashboard(&mut self) {
        self.seq += 1;
        let snapshot = data::snapshot(self);
        self.broadcast(snapshot);
    }

    pub fn pane_mut(&mut self, key: &str) -> Option<&mut PaneState> {
        self.panes.iter_mut().find(|p| p.key == key)
    }

    pub fn note(&mut self, line: String) {
        eprintln!("{line}");
        self.log.push(line);
        if self.log.len() > 500 {
            self.log.remove(0);
        }
    }

    pub fn settle(&mut self, key: &str) {
        if let Some(p) = self.pane_mut(key) {
            p.rail = "idle".into();
            p.reason = None;
            p.menu = None;
            p.question = None;
            p.snoozed = false;
        }
        self.push_workspace();
        self.push_dashboard();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_formats_epoch_and_a_known_day() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(1_797_539_349_000), "2026-12-17T20:29:09.000Z");
    }

    #[test]
    fn settle_clears_the_question() {
        let mut world = World::new(Role::Full, TINY_JPEG.to_vec());
        assert!(world.panes[1].asked());
        world.settle("pane2");
        assert!(!world.panes[1].asked());
        assert!(world.panes[1].menu.is_none());
        assert_eq!(world.rev, 2);
    }

    #[test]
    fn broadcast_drops_closed_sinks() {
        let mut world = World::new(Role::Full, TINY_JPEG.to_vec());
        let (tx, rx) = std::sync::mpsc::channel();
        world.add_sink(tx);
        drop(rx);
        world.broadcast(json!({"t": "x"}));
        assert!(world.sinks.is_empty());
    }
}
