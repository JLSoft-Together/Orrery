use serde::{Deserialize, Serialize};

pub const TODO_TAGS: [&str; 4] = ["TODO", "FIXME", "HACK", "XXX"];

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Match {
    pub path: String,
    pub line: f64,
    pub col: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TodoMatch {
    pub path: String,
    pub line: f64,
    pub col: f64,
    pub text: String,
    pub tag: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct TagCounts {
    pub todo: usize,
    pub fixme: usize,
    pub hack: usize,
    pub xxx: usize,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn utf16_skip(text: &str, units: usize) -> &str {
    let mut n = 0;
    for (i, c) in text.char_indices() {
        if n >= units {
            return &text[i..];
        }
        n += c.len_utf16();
    }
    ""
}

fn scan_any(text: &str) -> Option<&'static str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (k, &(i, _)) in chars.iter().enumerate() {
        if k > 0 && is_word(chars[k - 1].1) {
            continue;
        }
        for t in TODO_TAGS {
            if text[i..].starts_with(t) && !text[i + t.len()..].chars().next().is_some_and(is_word) {
                return Some(t);
            }
        }
    }
    None
}

pub fn tag_of(m: &Match) -> Option<&'static str> {
    let skip = if m.col.is_finite() && m.col > 1.0 { (m.col - 1.0) as usize } else { 0 };
    let at = utf16_skip(&m.text, skip);
    for t in TODO_TAGS {
        if at.starts_with(t) && !at[t.len()..].chars().next().is_some_and(is_word) {
            return Some(t);
        }
    }
    scan_any(&m.text)
}

pub fn todo_matches(matches: &[Match]) -> Vec<TodoMatch> {
    matches
        .iter()
        .filter_map(|m| tag_of(m).map(|t| TodoMatch { path: m.path.clone(), line: m.line, col: m.col, text: m.text.clone(), tag: t.to_string() }))
        .collect()
}

pub fn tag_counts(items: &[TodoMatch]) -> TagCounts {
    let n = |t: &str| items.iter().filter(|m| m.tag == t).count();
    TagCounts { todo: n("TODO"), fixme: n("FIXME"), hack: n("HACK"), xxx: n("XXX") }
}

pub fn only_tag(items: &[TodoMatch], tag: Option<&str>) -> Vec<TodoMatch> {
    items.iter().filter(|m| tag.is_none_or(|t| m.tag == t)).cloned().collect()
}
