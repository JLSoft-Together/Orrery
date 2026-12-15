use super::parse::TermMenu;
use super::text::{js_trim, unframe, BORDER, TAB_BAR};

pub const QUESTION_MAX: usize = 160;
const MAX_LOOK: usize = 8;

fn flat(line: &str) -> String {
    js_trim(&unframe(line)).to_string()
}

fn clip(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() > QUESTION_MAX {
        format!("{}…", String::from_utf16_lossy(&units[..QUESTION_MAX - 1]))
    } else {
        text.to_string()
    }
}

pub fn menu_question(lines: &[String], menu: &TermMenu) -> String {
    let Some(first) = menu.items.first() else {
        return String::new();
    };
    let mut fallback = String::new();
    let mut seen = 0usize;
    let mut r = first.row as i64 - 1;
    while r >= 0 && seen < MAX_LOOK {
        let text = flat(lines.get(r as usize).map(|s| s.as_str()).unwrap_or(""));
        r -= 1;
        if text.is_empty() || BORDER.is_match(&text) || TAB_BAR.is_match(&text) {
            continue;
        }
        seen += 1;
        if text.ends_with('?') {
            return clip(&text);
        }
        if fallback.is_empty() {
            fallback = text;
        }
    }
    clip(&fallback)
}
