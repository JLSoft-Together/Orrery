use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StripItem {
    #[serde(default)]
    pub key: String,
    pub left: f64,
    pub width: f64,
}

pub fn strip_slot(items: &[StripItem], x: f64) -> usize {
    items.iter().position(|it| x < it.left + it.width / 2.0).unwrap_or(items.len())
}

pub fn slot_moves(order: &[String], key: &str, slot: i64) -> bool {
    let Some(from) = order.iter().position(|k| k == key) else { return false };
    let from = from as i64;
    slot >= 0 && slot <= order.len() as i64 && slot != from && slot != from + 1
}

pub fn caret_at(items: &[StripItem], slot: i64, gap: f64) -> Option<f64> {
    if items.is_empty() || slot < 0 || slot > items.len() as i64 {
        return None;
    }
    let slot = slot as usize;
    if slot < items.len() {
        return Some(items[slot].left - gap / 2.0);
    }
    let last = &items[items.len() - 1];
    Some(last.left + last.width + gap / 2.0)
}

pub fn tab_move_index(all: &[String], visible: &[String], key: &str, slot: i64) -> Option<usize> {
    if !all.iter().any(|k| k == key) || !slot_moves(visible, key, slot) {
        return None;
    }
    let from = visible.iter().position(|k| k == key)? as i64;
    let rest: Vec<&String> = visible.iter().filter(|k| *k != key).collect();
    let others: Vec<&String> = all.iter().filter(|k| *k != key).collect();
    let pos = if slot > from { slot - 1 } else { slot };
    if let Some(next) = usize::try_from(pos).ok().and_then(|p| rest.get(p)) {
        return others.iter().position(|k| k == next);
    }
    let prev = usize::try_from(pos - 1).ok().and_then(|p| rest.get(p))?;
    others.iter().position(|k| k == prev).map(|i| i + 1)
}

pub fn step_slot(visible: &[String], key: &str, step: i64) -> Option<i64> {
    let from = visible.iter().position(|k| k == key)? as i64;
    let slot = if step > 0 { from + 2 } else { from - 1 };
    if slot < 0 || slot > visible.len() as i64 {
        None
    } else {
        Some(slot)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FlashKind {
    Waiting,
    Done,
    Error,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TabSignal {
    pub status: Option<String>,
    pub attention: Option<String>,
}

pub fn flash_kind(before: &TabSignal, now: &TabSignal) -> Option<FlashKind> {
    if now.status != before.status {
        match now.status.as_deref() {
            Some("waiting") => return Some(FlashKind::Waiting),
            Some("error") => return Some(FlashKind::Error),
            Some("idle") if before.status.as_deref() == Some("working") => return Some(FlashKind::Done),
            _ => {}
        }
    }
    match now.attention.as_deref() {
        Some(a) if now.attention != before.attention => match a {
            "waiting" => Some(FlashKind::Waiting),
            "done" => Some(FlashKind::Done),
            _ => None,
        },
        _ => None,
    }
}
