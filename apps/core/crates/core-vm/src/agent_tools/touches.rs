use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::entities::parse_ms;
use crate::remote::ser_num;

pub const AFTER_TURN_MS: f64 = 120_000.0;
pub const TURN_FALLBACK_MS: f64 = 600_000.0;
pub const TURN_SLACK_MS: f64 = 5_000.0;
pub const MAX_FILES: usize = 2000;
pub const MAX_AGENTS_PER_FILE: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchSpan {
    pub terminal_id: String,
    pub start: String,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub access: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchTerminal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub name: String,
    pub working: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_start: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_since: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTouch {
    pub terminal_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub name: String,
    pub kind: String,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchState {
    Read,
    Edit,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileTouchInfo {
    pub path: String,
    pub state: TouchState,
    pub touches: Vec<AgentTouch>,
    pub editors: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirTouchInfo {
    pub state: TouchState,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TouchIndex {
    pub files: Vec<(String, FileTouchInfo)>,
    pub dirs: BTreeMap<String, DirTouchInfo>,
}

impl TouchIndex {
    pub fn file(&self, key: &str) -> Option<&FileTouchInfo> {
        self.files.iter().find(|(k, _)| k == key).map(|(_, f)| f)
    }
}

pub fn is_fresh(span: &TouchSpan, term: &TouchTerminal, now: f64) -> bool {
    let at = parse_ms(&span.start);
    if at.is_nan() {
        return false;
    }
    if term.working {
        return at >= term.turn_start.unwrap_or(now - TURN_FALLBACK_MS) - TURN_SLACK_MS;
    }
    let Some(idle) = term.idle_since else { return false };
    if now - idle > AFTER_TURN_MS {
        return false;
    }
    at >= term.turn_start.unwrap_or(idle - TURN_FALLBACK_MS) - TURN_SLACK_MS
}

fn ancestors(key: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut end = key.rfind('/');
    while let Some(i) = end.filter(|i| *i > 0) {
        let dir = &key[..i];
        out.push(dir);
        end = dir.rfind('/');
    }
    out
}

pub fn build_touch_index(spans: &[TouchSpan], terms: &BTreeMap<String, TouchTerminal>, now: f64, key_of: impl Fn(&str) -> String) -> TouchIndex {
    let mut per_file: Vec<(String, String, Vec<AgentTouch>)> = Vec::new();
    let mut slot: BTreeMap<String, usize> = BTreeMap::new();
    for span in spans {
        let Some(path) = span.path.as_deref().filter(|p| !p.is_empty()) else { continue };
        let access = span.access.as_deref().unwrap_or("");
        if access != "edit" && access != "read" {
            continue;
        }
        let Some(term) = terms.get(&span.terminal_id) else { continue };
        if !is_fresh(span, term, now) {
            continue;
        }
        let key = key_of(path);
        let idx = match slot.get(&key) {
            Some(i) => *i,
            None => {
                if per_file.len() >= MAX_FILES {
                    continue;
                }
                per_file.push((key.clone(), path.to_string(), Vec::new()));
                slot.insert(key, per_file.len() - 1);
                per_file.len() - 1
            }
        };
        let by_term = &mut per_file[idx].2;
        let at = parse_ms(&span.start);
        let prev = by_term.iter().position(|t| t.terminal_id == span.terminal_id);
        if prev.is_none() && by_term.len() >= MAX_AGENTS_PER_FILE {
            continue;
        }
        let prev_t = prev.map(|i| by_term[i].clone());
        let kind = if prev_t.as_ref().is_some_and(|p| p.kind == "edit") || access == "edit" { "edit" } else { "read" };
        let when = match &prev_t {
            Some(p) if p.kind == kind => p.at.max(at),
            _ if kind == access => at,
            Some(p) => p.at,
            None => at,
        };
        let touch = AgentTouch { terminal_id: span.terminal_id.clone(), provider: term.provider.clone(), name: term.name.clone(), kind: kind.to_string(), at: when };
        match prev {
            Some(i) => by_term[i] = touch,
            None => by_term.push(touch),
        }
    }
    let mut index = TouchIndex::default();
    for (key, path, mut touches) in per_file {
        touches.sort_by(|a, b| {
            let ea = a.kind == "edit";
            let eb = b.kind == "edit";
            eb.cmp(&ea).then(b.at.partial_cmp(&a.at).unwrap_or(std::cmp::Ordering::Equal))
        });
        let editors = touches.iter().filter(|t| t.kind == "edit").count();
        let state = match editors {
            0 => TouchState::Read,
            1 => TouchState::Edit,
            _ => TouchState::Conflict,
        };
        for dir in ancestors(&key) {
            let cur = index.dirs.get(dir).map(|d| d.state);
            if cur.is_none_or(|c| state > c) {
                index.dirs.insert(dir.to_string(), DirTouchInfo { state });
            }
        }
        index.files.push((key, FileTouchInfo { path, state, touches, editors }));
    }
    index
}
