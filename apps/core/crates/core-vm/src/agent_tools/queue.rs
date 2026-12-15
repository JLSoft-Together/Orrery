use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::{cut_utf16, js_trim};

pub const QUEUE_STORAGE_PREFIX: &str = "ccm.promptQueue.";
pub const QUEUE_MAX_ITEMS: usize = 50;
pub const QUEUE_MAX_TEXT: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PromptQueue {
    pub items: Vec<QueueItem>,
    #[serde(default)]
    pub paused: bool,
}

pub fn queue_key(pane_key: &str) -> String {
    format!("{QUEUE_STORAGE_PREFIX}{pane_key}")
}

pub fn empty_queue() -> PromptQueue {
    PromptQueue::default()
}

fn clean(text: &str) -> String {
    cut_utf16(js_trim(text), QUEUE_MAX_TEXT).to_string()
}

pub fn add_item(q: &PromptQueue, text: &str, id: &str) -> PromptQueue {
    let clean = clean(text);
    if clean.is_empty() || q.items.len() >= QUEUE_MAX_ITEMS {
        return q.clone();
    }
    let mut next = q.clone();
    next.items.push(QueueItem { id: id.to_string(), text: clean });
    next
}

pub fn edit_item(q: &PromptQueue, id: &str, text: &str) -> PromptQueue {
    let clean = clean(text);
    if clean.is_empty() {
        return remove_item(q, id);
    }
    let mut next = q.clone();
    for it in next.items.iter_mut().filter(|it| it.id == id) {
        it.text = clean.clone();
    }
    next
}

pub fn remove_item(q: &PromptQueue, id: &str) -> PromptQueue {
    PromptQueue { items: q.items.iter().filter(|it| it.id != id).cloned().collect(), paused: q.paused }
}

pub fn move_item(q: &PromptQueue, id: &str, delta: f64) -> PromptQueue {
    let Some(from) = q.items.iter().position(|it| it.id == id) else { return q.clone() };
    let last = q.items.len() as f64 - 1.0;
    let to = (from as f64 + delta).min(last).max(0.0);
    let to = if to.is_nan() { 0 } else { to as usize };
    if to == from {
        return q.clone();
    }
    let mut next = q.clone();
    let item = next.items.remove(from);
    next.items.insert(to, item);
    next
}

pub fn set_paused(q: &PromptQueue, paused: bool) -> PromptQueue {
    PromptQueue { items: q.items.clone(), paused }
}

pub fn take_next(q: &PromptQueue) -> Option<(QueueItem, PromptQueue)> {
    let (item, rest) = q.items.split_first()?;
    Some((item.clone(), PromptQueue { items: rest.to_vec(), paused: q.paused }))
}

pub fn turn_ended(prev: Option<&str>, now: Option<&str>) -> bool {
    prev == Some("working") && now == Some("idle")
}

pub fn should_auto_fill(q: &PromptQueue, prev: Option<&str>, now: Option<&str>) -> bool {
    !q.paused && !q.items.is_empty() && turn_ended(prev, now)
}

pub fn parse_queue(raw: Option<&str>) -> PromptQueue {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return empty_queue() };
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return empty_queue() };
    if v.is_null() {
        return empty_queue();
    }
    let items = match v.get("items") {
        Some(Value::Array(list)) => list
            .iter()
            .filter_map(|it| {
                let id = it.get("id")?.as_str()?;
                let text = it.get("text")?.as_str()?;
                (!js_trim(text).is_empty()).then(|| QueueItem { id: id.to_string(), text: cut_utf16(text, QUEUE_MAX_TEXT).to_string() })
            })
            .take(QUEUE_MAX_ITEMS)
            .collect(),
        _ => Vec::new(),
    };
    PromptQueue { items, paused: v.get("paused") == Some(&Value::Bool(true)) }
}

pub fn serialize_queue(q: &PromptQueue) -> Option<String> {
    (!q.items.is_empty() || q.paused).then(|| serde_json::to_string(q).unwrap_or_default())
}
