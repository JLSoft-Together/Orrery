use std::collections::BTreeMap;

use core_desk::mcp::text::clean_note_text;
use serde_json::{json, Value};

use super::index::CallerPane;
use super::io::ServiceIo;

pub const NOTE_LEVELS: [&str; 3] = ["info", "attention", "done"];

#[derive(Clone, Debug, PartialEq)]
pub struct OwnerNote {
    pub text: String,
    pub level: String,
    pub at: String,
    pub merged: u64,
}

impl OwnerNote {
    pub fn to_json(&self) -> Value {
        json!({ "text": self.text, "level": self.level, "at": self.at, "merged": self.merged })
    }
}

#[derive(Default)]
pub struct Notes {
    by_terminal: BTreeMap<String, OwnerNote>,
}

impl Notes {
    pub fn add(&mut self, io: &dyn ServiceIo, terminal_id: &str, note: OwnerNote) {
        self.by_terminal.retain(|id, _| io.terminal(id).is_some_and(|t| !t.stale()));
        self.by_terminal.insert(terminal_id.to_owned(), note);
    }

    pub fn get(&self, terminal_id: &str) -> Option<&OwnerNote> {
        self.by_terminal.get(terminal_id)
    }

    pub fn to_json(&self) -> Value {
        Value::Object(self.by_terminal.iter().map(|(k, n)| (k.clone(), n.to_json())).collect())
    }

    pub fn len(&self) -> usize {
        self.by_terminal.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_terminal.is_empty()
    }
}

fn merged_of(v: Option<&Value>) -> u64 {
    let f = v.and_then(Value::as_f64).unwrap_or(0.0);
    if f.is_finite() && f > 0.0 {
        f.floor() as u64
    } else {
        0
    }
}

pub fn notify(io: &dyn ServiceIo, notes: &mut Notes, caller: Option<&CallerPane>, args: &Value) -> Value {
    let text = args.get("text").and_then(Value::as_str).and_then(clean_note_text);
    let level = args.get("level").and_then(Value::as_str).filter(|l| NOTE_LEVELS.contains(l));
    let (Some(caller), Some(text), Some(level)) = (caller, text, level) else {
        return json!({ "ok": false, "error": if caller.is_some() { "failed" } else { "caller" } });
    };
    if let Some(tid) = &caller.terminal_id {
        let at = core_prefs::iso(io.now_ms());
        notes.add(io, tid, OwnerNote { text, level: level.to_owned(), at, merged: merged_of(args.get("merged")) });
    }
    let mut out = json!({ "ok": true, "tool": "notify_owner", "name": caller.name });
    if let Some(tid) = &caller.terminal_id {
        out["terminalId"] = json!(tid);
    }
    out["inbox"] = json!(caller.terminal_id.is_some());
    out
}
