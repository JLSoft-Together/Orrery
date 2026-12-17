pub use crate::ui::kit::log_graph::{ROW_H, graph_width};
use crate::ui::tokens::Size;

pub const SUBJECT_MIN: f32 = 240.0;
pub const LOAD_AHEAD: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Columns {
    pub author: bool,
    pub date: bool,
}

pub fn columns_for(width: f32, graph: f32) -> Columns {
    let base = graph + SUBJECT_MIN;
    Columns { author: width >= base + f32::from(Size::LOG_AUTHOR), date: width >= base + f32::from(Size::LOG_AUTHOR) + f32::from(Size::LOG_DATE) }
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
