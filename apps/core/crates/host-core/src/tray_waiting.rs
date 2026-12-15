use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use crate::core::HostCore;
use crate::sync::lock;
use crate::ui::Target;

pub const MAX_ROWS: usize = 8;
pub const MAX_TEXT: usize = 60;
const MAX_ID: usize = 200;
const MAX_FIELD: usize = 30;
pub const PREFIX: &str = "wait:";
const FOCUS_ASK: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    pub id: String,
    pub agent: String,
    pub project: String,
    pub question: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Waiting {
    pub total: usize,
    pub running: usize,
    pub errors: usize,
    pub rows: Vec<Row>,
}

pub fn clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let head: String = flat.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", head.trim_end())
}

pub fn parse(raw: &Value) -> Waiting {
    let list = raw.get("rows").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let mut rows = Vec::new();
    for item in list {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|s| !s.is_empty() && s.chars().count() <= MAX_ID) else { continue };
        if rows.iter().any(|r: &Row| r.id == id) {
            continue;
        }
        let field = |k: &str, max: usize| clip(item.get(k).and_then(Value::as_str).unwrap_or(""), max);
        rows.push(Row { id: id.to_owned(), agent: field("agent", MAX_FIELD), project: field("project", MAX_FIELD), question: field("question", MAX_TEXT) });
    }
    let total = raw.get("total").and_then(Value::as_u64).map_or(rows.len(), |n| n as usize).max(rows.len());
    rows.truncate(MAX_ROWS);
    let count = |k: &str| raw.get(k).and_then(Value::as_u64).map_or(0, |n| n.min(9999) as usize);
    Waiting { total, running: count("running"), errors: count("errors"), rows }
}

pub fn row_label(row: &Row) -> String {
    let who = match (row.agent.is_empty(), row.project.is_empty()) {
        (false, false) => format!("{} - {}", row.agent, row.project),
        (false, true) => row.agent.clone(),
        (true, false) => row.project.clone(),
        (true, true) => String::new(),
    };
    match (who.is_empty(), row.question.is_empty()) {
        (_, true) => who,
        (true, false) => row.question.clone(),
        (false, false) => format!("{who}: {}", row.question),
    }
}

pub fn item_id(row: &Row) -> String {
    format!("{PREFIX}{}", row.id)
}

pub fn terminal_of(menu_id: &str) -> Option<&str> {
    menu_id.strip_prefix(PREFIX).filter(|s| !s.is_empty())
}

pub fn header(template: &str, total: usize) -> String {
    template.replace("{n}", &total.to_string())
}

pub const HEAD_ID: &str = "wait-head";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}

pub fn entries(w: &Waiting, header_template: &str) -> Vec<Entry> {
    if w.rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![Entry { id: HEAD_ID.to_owned(), label: header(header_template, w.total), enabled: false }];
    for row in &w.rows {
        let label = row_label(row);
        out.push(Entry { id: item_id(row), label: if label.is_empty() { row.id.clone() } else { label }, enabled: true });
    }
    out
}

#[derive(Default)]
pub struct TrayWaiting {
    current: Mutex<Option<Waiting>>,
}

impl TrayWaiting {
    pub fn current(&self) -> Waiting {
        lock(&self.current).clone().unwrap_or_default()
    }

    pub fn set(&self, raw: &Value) -> bool {
        let next = parse(raw);
        let mut slot = lock(&self.current);
        if slot.as_ref().unwrap_or(&Waiting::default()) == &next {
            return false;
        }
        *slot = Some(next);
        true
    }
}

pub fn open(core: &Arc<HostCore>, terminal: String) {
    let core = Arc::downgrade(core);
    let spawned = std::thread::Builder::new().name("tray-waiting-open".into()).spawn(move || {
        let Some(core) = core.upgrade() else { return };
        let ui = core.ui();
        ui.show_main();
        if !core.workspace().focus_terminal(&terminal, FOCUS_ASK) {
            ui.emit(Target::Main, "ccm:select", json!(terminal));
        }
    });
    if let Err(e) = spawned {
        eprintln!("[host] tray waiting open: {e}");
    }
}

#[cfg(test)]
mod tests;
