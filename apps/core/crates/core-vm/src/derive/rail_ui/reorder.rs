use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlotBox {
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HitBox {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

pub fn reorder_slot(boxes: &[SlotBox], y: f64, range: Option<(f64, f64)>) -> f64 {
    let slot = boxes.iter().position(|r| y < r.top + (r.bottom - r.top) / 2.0).unwrap_or(boxes.len()) as f64;
    match range {
        None => slot,
        Some((lo, hi)) => slot.max(lo).min(hi),
    }
}

pub fn drop_index(from: f64, slot: f64) -> Option<f64> {
    if from < 0.0 || slot < 0.0 {
        return None;
    }
    let to = if slot > from { slot - 1.0 } else { slot };
    (to != from).then_some(to)
}

pub fn section_range(sections: &[serde_json::Value], from: usize) -> Option<(f64, f64)> {
    let id = sections.get(from)?;
    let mut lo = from;
    let mut hi = from + 1;
    while lo > 0 && &sections[lo - 1] == id {
        lo -= 1;
    }
    while hi < sections.len() && &sections[hi] == id {
        hi += 1;
    }
    Some((lo as f64, hi as f64))
}

pub fn line_edge(boxes: &[SlotBox], slot: f64, gap: f64) -> Option<f64> {
    let last = boxes.last()?;
    Some(match boxes.get(slot as usize).filter(|_| slot >= 0.0) {
        Some(b) => b.top - gap,
        None => last.bottom + gap,
    })
}

pub fn inside_box(b: &HitBox, x: f64, y: f64) -> bool {
    x >= b.left && x <= b.right && y >= b.top && y <= b.bottom
}
