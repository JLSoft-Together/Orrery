use serde::{Deserialize, Serialize};

use super::clean::js_number;
use crate::js::js_trim;

pub const ORGANIZE_MAX_RULES: usize = 30;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct OrganizeRule {
    pub kind: String,
    pub value: String,
    pub folder: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct JunkItem {
    pub path: String,
    pub state: String,
}

pub fn junk_preselect(items: &[JunkItem]) -> Vec<String> {
    items.iter().filter(|i| i.state != "unknown").map(|i| i.path.clone()).collect()
}

pub fn empty_rule(kind: Option<&str>) -> OrganizeRule {
    OrganizeRule { kind: kind.unwrap_or("ext").to_string(), value: String::new(), folder: String::new() }
}

fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

fn ext_ok(v: &str) -> bool {
    let v = v.strip_prefix('*').unwrap_or(v);
    let v = v.strip_prefix('.').unwrap_or(v);
    (1..=16).contains(&units(v)) && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'!' | b'-'))
}

pub fn rule_valid(r: &OrganizeRule) -> bool {
    let folder = js_trim(&r.folder);
    if folder.is_empty() || units(folder) > 64 || folder.chars().any(|c| matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')) || folder.ends_with('.') || folder == ".." {
        return false;
    }
    let v = js_trim(&r.value);
    match r.kind.as_str() {
        "ext" => ext_ok(v),
        "size" => {
            let n = js_number(&serde_json::Value::String(v.to_string()));
            n.is_finite() && n > 0.0
        }
        _ => units(v) > 0 && units(v) <= 64,
    }
}
