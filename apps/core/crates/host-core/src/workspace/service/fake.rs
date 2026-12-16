use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use core_vm::remote::menu::MenuLike;
use core_vm::workspace::pane_state::McpFacts;

use super::io::{PaneLink, PanePlace, ServiceIo, ShellExit, TermInfo};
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
    pub terms_json: Mutex<Vec<Value>>,
    pub links: Mutex<HashMap<String, PaneLink>>,
    pub typed: Mutex<Vec<(String, Vec<u8>)>>,
    pub type_fail: Mutex<bool>,
    pub menus: Mutex<HashMap<String, MenuLike>>,
    pub answered: Mutex<Vec<(String, String, u8)>>,
    pub inbox: Mutex<HashMap<String, Value>>,
    pub revealed: Mutex<Vec<String>>,
    pub published: Mutex<Vec<Value>>,
    pub changes: Mutex<Vec<u64>>,
    pub exits: Mutex<HashMap<String, i32>>,
    pub tails: Mutex<HashMap<String, String>>,
    pub toasts: Mutex<Vec<(String, String)>>,
    pub watched: Mutex<Vec<(String, Option<String>)>>,
    pub mcp: Mutex<HashMap<String, McpFacts>>,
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

    pub fn with_terminals_json(self, list: Vec<Value>) -> FakeIo {
        *lock(&self.terms_json) = list;
        self
    }

    pub fn with_link(self, pane_key: &str, session_id: &str, terminal_id: Option<&str>) -> FakeIo {
        lock(&self.links).insert(pane_key.to_owned(), PaneLink { session_id: session_id.to_owned(), terminal_id: terminal_id.map(str::to_owned), running: true });
        self
    }

    pub fn with_menu(self, pane_key: &str, menu: MenuLike) -> FakeIo {
        lock(&self.menus).insert(pane_key.to_owned(), menu);
        self
    }

    pub fn with_inbox(self, pane_key: &str, item: Value) -> FakeIo {
        lock(&self.inbox).insert(pane_key.to_owned(), item);
        self
    }

    pub fn with_exit(self, pane_key: &str, code: i32) -> FakeIo {
        lock(&self.exits).insert(pane_key.to_owned(), code);
        self
    }

    pub fn with_tail(self, pane_key: &str, text: &str) -> FakeIo {
        lock(&self.tails).insert(pane_key.to_owned(), text.to_owned());
        self
    }

    pub fn failing_type(self) -> FakeIo {
        *lock(&self.type_fail) = true;
        self
    }

    pub fn typed_text(&self) -> Vec<(String, String)> {
        lock(&self.typed).iter().map(|(k, b)| (k.clone(), String::from_utf8_lossy(b).into_owned())).collect()
    }

    pub fn with_mcp(self, session_id: &str, facts: McpFacts) -> FakeIo {
        lock(&self.mcp).insert(session_id.to_owned(), facts);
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

    fn set_pref(&self, key: &str, value: &str) {
        lock(&self.prefs).insert(key.to_owned(), value.to_owned());
    }

    fn terminals(&self) -> Vec<Value> {
        lock(&self.terms_json).clone()
    }

    fn pane_link(&self, pane_key: &str) -> Option<PaneLink> {
        lock(&self.links).get(pane_key).cloned()
    }

    fn type_into(&self, pane_key: &str, bytes: &[u8]) -> Result<(), String> {
        if *lock(&self.type_fail) {
            return Err("pane not ready".into());
        }
        lock(&self.typed).push((pane_key.to_owned(), bytes.to_vec()));
        Ok(())
    }

    fn menu_of(&self, pane_key: &str) -> Option<MenuLike> {
        lock(&self.menus).get(pane_key).cloned()
    }

    fn answer_menu(&self, pane_key: &str, sig: &str, index: u8) -> Result<(), String> {
        let menu = lock(&self.menus).get(pane_key).cloned().ok_or("no menu on screen")?;
        match core_vm::remote::menu::pick_for_phone(Some(&menu), sig, i64::from(index)) {
            core_vm::remote::menu::PickOutcome::Item { .. } => {
                lock(&self.answered).push((pane_key.to_owned(), sig.to_owned(), index));
                Ok(())
            }
            core_vm::remote::menu::PickOutcome::Error { .. } => Err("menu changed".into()),
        }
    }

    fn inbox_of(&self, pane_key: &str) -> Option<Value> {
        lock(&self.inbox).get(pane_key).cloned()
    }

    fn reveal(&self, pane_key: &str) {
        lock(&self.revealed).push(pane_key.to_owned());
    }

    fn changed(&self, rev: u64) {
        lock(&self.changes).push(rev);
    }

    fn publish_summary(&self, summary: &Value) -> bool {
        lock(&self.published).push(summary.clone());
        true
    }

    fn shell_exit(&self, pane_key: &str) -> Option<ShellExit> {
        let exits = lock(&self.exits);
        exits.get(pane_key).or_else(|| exits.get("*")).map(|c| ShellExit { code: *c })
    }

    fn tail(&self, pane_key: &str, _lines: usize) -> Option<String> {
        lock(&self.tails).get(pane_key).cloned()
    }

    fn toast(&self, text: &str, detail: &str) {
        lock(&self.toasts).push((text.to_owned(), detail.to_owned()));
    }

    fn watch_status(&self, pane_key: &str, dir: Option<&str>) {
        lock(&self.watched).push((pane_key.to_owned(), dir.map(str::to_owned)));
    }

    fn mcp_facts(&self, session_id: &str) -> McpFacts {
        lock(&self.mcp).get(session_id).copied().unwrap_or_default()
    }
}
