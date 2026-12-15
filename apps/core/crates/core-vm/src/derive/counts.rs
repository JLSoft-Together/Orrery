use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::inbox::InboxReason;
use crate::js::{collapse_space, js_space, js_trim};
use crate::js_re::Re;
use crate::notify::badge::needs_answer;
use crate::remote::ser_num;
use crate::text::mask_text;

pub const TRAY_MAX_ROWS: usize = 8;
pub const TRAY_MAX_TEXT: usize = 60;

const SECRETS: [(&str, &str); 6] = [
    (r"\bsk-[A-Za-z0-9_-]{16,}", "g"),
    (r"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b", "g"),
    (r"\bxox[abprs]-[A-Za-z0-9-]{10,}", "g"),
    (r"\bBearer\s+[A-Za-z0-9._~+/=-]{12,}", "gi"),
    (r"\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{6,}", "g"),
    (r"\b(?:password|passwd|secret|token|api[_-]?key)\s*[:=]\s*\S+", "gi"),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrayRow {
    pub id: String,
    pub agent: String,
    pub project: String,
    pub question: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrayPayload {
    #[serde(serialize_with = "ser_num")]
    pub total: f64,
    pub rows: Vec<TrayRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayItem {
    pub reason: InboxReason,
    #[serde(default)]
    pub terminal_id: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TrayTerminal {
    pub provider: Option<String>,
    pub cwd: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TrayCounts {
    #[serde(serialize_with = "ser_num")]
    pub running: f64,
    #[serde(serialize_with = "ser_num")]
    pub errors: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TrayCountTerminal {
    pub status: Option<String>,
    pub cwd: Option<String>,
}

pub fn clip(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_string();
    }
    let head: String = chars[..max.saturating_sub(1)].iter().collect();
    format!("{}…", head.trim_end_matches(js_space))
}

fn replace_all(re: &Re, text: &str, with: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (start, caps) in re.find_all(text) {
        let len = caps.first().and_then(|c| c.as_deref()).map_or(0, |c| c.chars().count());
        out.extend(&chars[at..start]);
        out.push_str(with);
        at = start + len;
    }
    out.extend(&chars[at..]);
    out
}

pub fn tray_mask_secrets(text: &str) -> String {
    SECRETS.iter().fold(mask_text(text), |s, (src, flags)| replace_all(&Re::new(src, flags), &s, "•••"))
}

pub fn clean_question(text: Option<&str>) -> String {
    match text.filter(|t| !t.is_empty()) {
        None => String::new(),
        Some(t) => clip(&tray_mask_secrets(js_trim(&collapse_space(t))), TRAY_MAX_TEXT),
    }
}

pub fn folder_of(cwd: Option<&str>) -> String {
    cwd.unwrap_or("").replace('\\', "/").split('/').rfind(|s| !s.is_empty()).unwrap_or("").to_string()
}

fn agent_label(provider: Option<&str>) -> String {
    match provider {
        Some("claude") => "Claude".into(),
        Some("codex") => "Codex".into(),
        Some("deepseek") => "DeepSeek".into(),
        Some(p) => p.to_string(),
        None => String::new(),
    }
}

pub fn tray_payload(items: &[TrayItem], by_id: &BTreeMap<String, TrayTerminal>, allows: &dyn Fn(Option<&str>) -> bool) -> TrayPayload {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut rows = Vec::new();
    for item in items {
        let Some(id) = item.terminal_id.as_deref().filter(|i| !i.is_empty()) else { continue };
        if seen.contains(id) || !needs_answer(item.reason) {
            continue;
        }
        let term = by_id.get(id);
        let cwd = term.and_then(|t| t.cwd.as_deref());
        if !allows(cwd) {
            continue;
        }
        seen.insert(id);
        rows.push(TrayRow {
            id: id.to_string(),
            agent: agent_label(term.and_then(|t| t.provider.as_deref())),
            project: clip(&tray_mask_secrets(&folder_of(cwd)), 30),
            question: clean_question(item.question.as_deref()),
        });
    }
    let total = rows.len() as f64;
    rows.truncate(TRAY_MAX_ROWS);
    TrayPayload { total, rows }
}

pub fn tray_counts(terminals: &[TrayCountTerminal], allows: &dyn Fn(Option<&str>) -> bool) -> TrayCounts {
    let (mut running, mut errors) = (0.0, 0.0);
    for t in terminals {
        if !allows(t.cwd.as_deref()) {
            continue;
        }
        match t.status.as_deref() {
            Some("working") => running += 1.0,
            Some("error") => errors += 1.0,
            _ => {}
        }
    }
    TrayCounts { running, errors }
}
