use core_vm::graph::{GraphRow, MAX_LANES};

pub const ROW_H: f32 = 24.0;
pub const LANE_W: f32 = 12.0;
pub const GRAPH_PAD: f32 = 8.0;
pub const DOT_R: f32 = 3.5;
pub const STROKE: f32 = 1.5;
pub const AUTHOR_W: f32 = 130.0;
pub const DATE_W: f32 = 140.0;
pub const SUBJECT_MIN: f32 = 240.0;
pub const LOAD_AHEAD: usize = 40;
pub const PALETTE: usize = 8;
const CURVE_STEPS: usize = 8;

pub fn lane_x(i: usize) -> f32 {
    GRAPH_PAD + i.min(MAX_LANES - 1) as f32 * LANE_W
}

pub fn graph_width(lanes: usize) -> f32 {
    GRAPH_PAD * 2.0 + (lanes.clamp(1, MAX_LANES) - 1) as f32 * LANE_W
}

pub fn color_slot(color: u32) -> usize {
    color as usize % PALETTE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub slot: usize,
}

impl Seg {
    pub fn straight(&self) -> bool {
        (self.x0 - self.x1).abs() < f32::EPSILON
    }

    pub fn points(&self) -> Vec<(f32, f32)> {
        if self.straight() {
            return vec![(self.x0, self.y0), (self.x1, self.y1)];
        }
        let mid = (self.y0 + self.y1) / 2.0;
        (0..=CURVE_STEPS)
            .map(|i| {
                let t = i as f32 / CURVE_STEPS as f32;
                let u = 1.0 - t;
                let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                (a * self.x0 + b * self.x0 + c * self.x1 + d * self.x1, a * self.y0 + b * mid + c * mid + d * self.y1)
            })
            .collect()
    }
}

pub fn segments(row: &GraphRow, height: f32) -> Vec<Seg> {
    let mut seen: Vec<(i32, i32, bool, usize)> = Vec::new();
    let mut out = Vec::new();
    for e in &row.edges {
        let top = e.half == core_vm::graph::Half::Top;
        let (y0, y1) = if top { (0.0, height / 2.0) } else { (height / 2.0, height) };
        let (x0, x1, slot) = (lane_x(e.from), lane_x(e.to), color_slot(e.color));
        let key = ((x0 * 10.0) as i32, (x1 * 10.0) as i32, top, slot);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(Seg { x0, y0, x1, y1, slot });
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Columns {
    pub author: bool,
    pub date: bool,
}

pub fn columns_for(width: f32, graph: f32) -> Columns {
    let base = graph + SUBJECT_MIN;
    Columns { author: width >= base + AUTHOR_W, date: width >= base + AUTHOR_W + DATE_W }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Open,
    CopyHash,
    CommitPrev,
    CommitNext,
    HunkPrev,
    HunkNext,
    FilePrev,
    FileNext,
    Escape,
}

pub fn key_of(key: &str, ctrl: bool, alt: bool, shift: bool) -> Option<LogKey> {
    let plain = !ctrl && !alt;
    Some(match key {
        "c" if ctrl && !alt && !shift => LogKey::CopyHash,
        "up" if alt && !ctrl && !shift => LogKey::CommitPrev,
        "down" if alt && !ctrl && !shift => LogKey::CommitNext,
        "f7" if !ctrl && !alt => if shift { LogKey::HunkPrev } else { LogKey::HunkNext },
        "down" | "j" if plain && !shift => LogKey::Down,
        "up" | "k" if plain && !shift => LogKey::Up,
        "pagedown" if plain => LogKey::PageDown,
        "pageup" if plain => LogKey::PageUp,
        "home" if plain => LogKey::Home,
        "end" if plain => LogKey::End,
        "enter" if plain => LogKey::Open,
        "]" if plain => LogKey::FileNext,
        "[" if plain => LogKey::FilePrev,
        "escape" => LogKey::Escape,
        _ => return None,
    })
}

pub fn page_size(viewport_h: f32) -> usize {
    ((viewport_h / ROW_H).floor() as usize).saturating_sub(1).max(1)
}

pub fn move_target(key: LogKey, at: Option<usize>, count: usize, page: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let (cur, last) = (at.unwrap_or(0), count - 1);
    Some(match key {
        LogKey::Down | LogKey::CommitNext => if at.is_none() { 0 } else { (cur + 1).min(last) },
        LogKey::Up | LogKey::CommitPrev => cur.saturating_sub(1),
        LogKey::PageDown => (cur + page).min(last),
        LogKey::PageUp => cur.saturating_sub(page),
        LogKey::Home => 0,
        LogKey::End => last,
        _ => return None,
    })
}

pub fn wants_more(last_visible: usize, count: usize) -> bool {
    count > 0 && last_visible + LOAD_AHEAD >= count
}

pub const SPLIT_MIN: f32 = 0.2;
pub const SPLIT_MAX: f32 = 0.8;
pub const SPLIT_DEFAULT: f32 = 0.45;
pub const SIDE_MIN_PX: f32 = 200.0;
pub const SIDE_MAX_PX: f32 = 720.0;

pub fn clamp_split(f: f32) -> f32 {
    if f.is_finite() { f.clamp(SPLIT_MIN, SPLIT_MAX) } else { SPLIT_DEFAULT }
}

pub fn clamp_side_px(w: f32) -> f32 {
    if w.is_finite() { w.clamp(SIDE_MIN_PX, SIDE_MAX_PX) } else { SIDE_MIN_PX }
}

pub fn split_from_drag(y: f32, height: f32) -> f32 {
    if height <= 0.0 { SPLIT_DEFAULT } else { clamp_split(y / height) }
}

pub fn valid_day(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return true;
    }
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !s.char_indices().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return false;
    }
    let (y, m, d): (u32, u32, u32) = match (s[0..4].parse(), s[5..7].parse(), s[8..10].parse()) {
        (Ok(y), Ok(m), Ok(d)) => (y, m, d),
        _ => return false,
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if leap { 29 } else { 28 },
        _ => return false,
    };
    y >= 1 && (1..=days).contains(&d)
}

pub fn short_hash(hash: &str) -> String {
    hash.chars().take(8).collect()
}

#[cfg(test)]
mod tests;
