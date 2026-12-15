use serde::Serialize;

use crate::derive::rail::RailState;
use crate::js::{collapse_space, js_trim};
use crate::remote::ser_num;

pub const CHIP_CLIP: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ElapsedUnit {
    S,
    M,
    H,
    D,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ElapsedParts {
    pub unit: ElapsedUnit,
    #[serde(serialize_with = "ser_num")]
    pub n: f64,
}

pub fn elapsed_parts(ms: f64) -> Option<ElapsedParts> {
    let s = (ms.max(0.0) / 1000.0).floor();
    if s < 1.0 {
        return None;
    }
    if s < 60.0 {
        return Some(ElapsedParts { unit: ElapsedUnit::S, n: s });
    }
    let m = (s / 60.0).floor();
    if m < 60.0 {
        return Some(ElapsedParts { unit: ElapsedUnit::M, n: m });
    }
    let h = (m / 60.0).floor();
    if h < 24.0 {
        return Some(ElapsedParts { unit: ElapsedUnit::H, n: h });
    }
    Some(ElapsedParts { unit: ElapsedUnit::D, n: (h / 24.0).floor() })
}

pub fn tool_line(name: Option<&str>, summary: Option<&str>) -> Option<String> {
    let head = js_trim(name.unwrap_or(""));
    let tail = js_trim(&collapse_space(summary.unwrap_or(""))).to_string();
    if head.is_empty() {
        return (!tail.is_empty()).then_some(tail);
    }
    if tail.is_empty() || tail == head {
        return Some(head.to_string());
    }
    Some(format!("{head} {tail}"))
}

pub fn clip_text(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_string();
    }
    let head: String = chars[..max.saturating_sub(1)].iter().collect();
    format!("{}…", head.trim_end_matches(crate::js::js_space))
}

pub fn chip_head(state: RailState, tool: Option<&str>, word: &str) -> String {
    match (state, tool.filter(|t| !t.is_empty())) {
        (RailState::Working, Some(t)) => clip_text(t, CHIP_CLIP),
        _ => word.to_string(),
    }
}

pub fn row_tool_line(state: RailState, tool: Option<&str>, wait_text: Option<&str>, state_text: Option<&str>) -> Option<String> {
    match state {
        RailState::Working => tool.map(String::from),
        RailState::Asked => wait_text.or(state_text).map(String::from),
        RailState::Failed => state_text.map(String::from),
        _ => None,
    }
}
