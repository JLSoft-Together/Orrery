use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::js::{collapse_space, cut_utf16, js_trim};
use crate::text::mask_secrets;

pub const PROMPT_FORMAT: &str = "orrery-saved-prompts";
pub const SCOPE_ALL: &str = "all";
pub const MAX_ITEMS: usize = 200;
pub const MAX_TITLE: usize = 80;
pub const MAX_BODY: usize = 4000;
pub const MAX_SCOPE: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPrompt {
    pub id: String,
    pub title: String,
    pub body: String,
    pub scope: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PromptDraft {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    pub body: String,
    pub scope: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PromptError {
    InvalidOp,
    InvalidId,
    InvalidTitle,
    InvalidBody,
    InvalidScope,
    TooMany,
    NotFound,
    Io,
    Unavailable,
}

pub const PROMPT_ERRORS: [PromptError; 9] = [
    PromptError::InvalidOp,
    PromptError::InvalidId,
    PromptError::InvalidTitle,
    PromptError::InvalidBody,
    PromptError::InvalidScope,
    PromptError::TooMany,
    PromptError::NotFound,
    PromptError::Io,
    PromptError::Unavailable,
];

pub fn to_prompt_error(v: &Value) -> PromptError {
    serde_json::from_value(v.clone()).unwrap_or(PromptError::Io)
}

pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_absolute(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')) || s.starts_with('/') || s.starts_with("\\\\")
}

pub fn is_prompt(v: &Value) -> bool {
    let Some(p) = v.as_object() else { return false };
    ["id", "title", "body", "scope"].iter().all(|k| p.get(*k).is_some_and(Value::is_string)) && p.get("updatedAt").is_some_and(Value::is_number)
}

fn is_control(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

pub fn has_control_chars(s: &str) -> bool {
    s.chars().any(is_control)
}

pub fn strip_control_chars(s: &str) -> String {
    s.chars().filter(|c| !is_control(*c)).collect()
}

pub fn normalize_body(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\r' {
            if it.peek() == Some(&'\n') {
                it.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

pub fn fits_draft(title: &str, body: &str, scope: &str) -> Option<PromptError> {
    let title = js_trim(title);
    if title.is_empty() || utf16_len(title) > MAX_TITLE {
        return Some(PromptError::InvalidTitle);
    }
    if js_trim(body).is_empty() || utf16_len(body) > MAX_BODY || has_control_chars(body) {
        return Some(PromptError::InvalidBody);
    }
    if scope != SCOPE_ALL && (utf16_len(scope) > MAX_SCOPE || !is_absolute(scope)) {
        return Some(PromptError::InvalidScope);
    }
    None
}

pub fn looks_secret(body: &str) -> bool {
    mask_secrets(body, "", "linux") != body
}

pub(crate) fn flat_first_line(text: &str) -> String {
    let first = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).find(|l| !js_trim(l).is_empty()).unwrap_or("");
    js_trim(&collapse_space(first)).to_string()
}

pub(crate) fn ellipsize(flat: &str, max: usize) -> String {
    if utf16_len(flat) > max {
        format!("{}…", cut_utf16(flat, max.saturating_sub(1)))
    } else {
        flat.to_string()
    }
}

pub fn auto_title(text: &str) -> String {
    ellipsize(&flat_first_line(text), 60)
}

pub fn base_name(path: &str) -> String {
    path.split(['\\', '/']).rfind(|p| !p.is_empty()).unwrap_or(path).to_string()
}

fn norm_path(p: &str) -> String {
    let slashed = p.replace('\\', "/");
    let slashed = slashed.trim_end_matches('/');
    let b = slashed.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        slashed.to_lowercase()
    } else {
        slashed.to_string()
    }
}

pub fn scope_matches(scope: &str, cwd: Option<&str>) -> bool {
    if scope == SCOPE_ALL {
        return true;
    }
    let Some(cwd) = cwd.filter(|c| !c.is_empty()) else { return false };
    let a = norm_path(scope);
    let b = norm_path(cwd);
    b == a || b.starts_with(&format!("{a}/"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRow {
    pub title: String,
    pub body: String,
    pub scope: String,
}

#[derive(Serialize)]
struct Export<'a> {
    format: &'a str,
    version: u8,
    #[serde(rename = "exportedAt")]
    exported_at: &'a str,
    prompts: Vec<ImportRow>,
}

pub fn export_text(items: &[SavedPrompt], exported_at: &str) -> String {
    let prompts = items.iter().map(|p| ImportRow { title: p.title.clone(), body: p.body.clone(), scope: p.scope.clone() }).collect();
    serde_json::to_string_pretty(&Export { format: PROMPT_FORMAT, version: 1, exported_at, prompts }).unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportResult {
    pub rows: Vec<ImportRow>,
    pub skipped: usize,
}

pub fn parse_import(raw: &Value) -> Option<ImportResult> {
    let list = match raw {
        Value::Array(a) => a,
        Value::Object(o) => match o.get("prompts").filter(|v| !v.is_null()).or_else(|| o.get("items")) {
            Some(Value::Array(a)) => a,
            _ => return None,
        },
        _ => return None,
    };
    let mut rows = Vec::new();
    let mut skipped = 0;
    let empty = json!({});
    for r in list {
        let p = if r.is_object() { r } else { &empty };
        let title = p.get("title").and_then(Value::as_str).map(js_trim).unwrap_or("").to_string();
        let body = p.get("body").and_then(Value::as_str).map(normalize_body).unwrap_or_default();
        let scope = p.get("scope").and_then(Value::as_str).unwrap_or(SCOPE_ALL).to_string();
        if fits_draft(&title, &body, &scope).is_some() || rows.len() >= MAX_ITEMS {
            skipped += 1;
        } else {
            rows.push(ImportRow { title, body, scope });
        }
    }
    Some(ImportResult { rows, skipped })
}
