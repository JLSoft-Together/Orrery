use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use super::io::{PanePlace, ServiceIo, TermInfo};
use crate::sync::lock;

#[derive(Default)]
pub struct FakeIo {
    pub desk: Mutex<HashMap<String, Value>>,
    pub desk_calls: Mutex<Vec<(String, Value, Option<String>)>>,
    pub slow: Mutex<HashMap<String, Duration>>,
    pub panes: Mutex<HashMap<String, PanePlace>>,
    pub pids: Mutex<HashMap<u32, String>>,
    pub terminals: Mutex<HashMap<String, TermInfo>>,
    pub prefs: Mutex<HashMap<String, String>>,
    pub now: Mutex<u64>,
    pub noted: Mutex<Vec<Value>>,
}

impl FakeIo {
    pub fn new() -> FakeIo {
        FakeIo::default()
    }

    pub fn with_desk(self, channel: &str, reply: Value) -> FakeIo {
        lock(&self.desk).insert(channel.to_owned(), reply);
        self
    }

    pub fn with_desk_for(self, channel: &str, first: &str, reply: Value) -> FakeIo {
        lock(&self.desk).insert(format!("{channel} {first}"), reply);
        self
    }

    pub fn with_pref(self, key: &str, value: &str) -> FakeIo {
        lock(&self.prefs).insert(key.to_owned(), value.to_owned());
        self
    }

    pub fn with_pane(self, from: &str, cwd: &str, pid: u32) -> FakeIo {
        lock(&self.panes).insert(from.to_owned(), PanePlace { cwd: cwd.to_owned(), live_cwd: None, pid });
        self
    }

    pub fn with_terminal(self, id: &str, pid: Option<u32>, info: TermInfo) -> FakeIo {
        if let Some(pid) = pid {
            lock(&self.pids).insert(pid, id.to_owned());
        }
        lock(&self.terminals).insert(id.to_owned(), info);
        self
    }

    pub fn with_now(self, ms: u64) -> FakeIo {
        *lock(&self.now) = ms;
        self
    }

    pub fn slow(self, channel: &str, wait: Duration) -> FakeIo {
        lock(&self.slow).insert(channel.to_owned(), wait);
        self
    }

    pub fn calls_to(&self, channel: &str) -> Vec<Value> {
        lock(&self.desk_calls).iter().filter(|c| c.0 == channel).map(|c| c.1.clone()).collect()
    }
}

impl ServiceIo for FakeIo {
    fn desk(&self, channel: &str, args: Value, project: Option<&str>) -> Option<Value> {
        let first = args.get(0).and_then(Value::as_str).map(|f| format!("{channel} {f}"));
        lock(&self.desk_calls).push((channel.to_owned(), args, project.map(str::to_owned)));
        let wait = lock(&self.slow).get(channel).copied();
        if let Some(w) = wait {
            std::thread::sleep(w);
        }
        let desk = lock(&self.desk);
        first.and_then(|k| desk.get(&k).cloned()).or_else(|| desk.get(channel).cloned())
    }

    fn pane(&self, from: &str) -> Option<PanePlace> {
        lock(&self.panes).get(from).cloned()
    }

    fn terminal_of_pid(&self, pid: u32) -> Option<String> {
        lock(&self.pids).get(&pid).cloned()
    }

    fn terminal(&self, id: &str) -> Option<TermInfo> {
        lock(&self.terminals).get(id).cloned()
    }

    fn pref(&self, key: &str) -> Option<String> {
        lock(&self.prefs).get(key).cloned()
    }

    fn now_ms(&self) -> u64 {
        *lock(&self.now)
    }

    fn notes_changed(&self, notes: &Value) {
        lock(&self.noted).push(notes.clone());
    }
}
