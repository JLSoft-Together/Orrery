use serde::Serialize;

use crate::js::js_trim;

const MAX_NAME_BYTES: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryNameProblem {
    Empty,
    Space,
    Control,
    Separator,
    Character,
    Reserved,
    Dot,
    Device,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EntryNameCheck {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<EntryNameProblem>,
}

fn no(reason: EntryNameProblem) -> EntryNameCheck {
    EntryNameCheck { ok: false, reason: Some(reason) }
}

fn is_device(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let stem = lower.split('.').next().unwrap_or("");
    let dotted_or_end = lower.len() == stem.len() || lower.as_bytes()[stem.len()] == b'.';
    let plain = matches!(stem, "con" | "prn" | "aux" | "nul");
    let numbered = stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && matches!(stem.as_bytes()[3], b'1'..=b'9');
    dotted_or_end && (plain || numbered)
}

pub fn check_entry_name(name: &str) -> EntryNameCheck {
    if name.is_empty() {
        return no(EntryNameProblem::Empty);
    }
    if name != js_trim(name) {
        return no(EntryNameProblem::Space);
    }
    if name.chars().any(|c| c <= '\u{1f}' || c == '\u{7f}') {
        return no(EntryNameProblem::Control);
    }
    if name.contains(['/', '\\']) {
        return no(EntryNameProblem::Separator);
    }
    if name.contains(['<', '>', ':', '"', '|', '?', '*']) {
        return no(EntryNameProblem::Character);
    }
    if name == "." || name == ".." {
        return no(EntryNameProblem::Reserved);
    }
    if name.ends_with('.') {
        return no(EntryNameProblem::Dot);
    }
    if is_device(name) {
        return no(EntryNameProblem::Device);
    }
    if name.len() > MAX_NAME_BYTES {
        return no(EntryNameProblem::Long);
    }
    EntryNameCheck { ok: true, reason: None }
}
