use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::diff::model::{DiffFile, LineType};
use crate::js::js_trim;

pub const COMMENTS_MAX: usize = 100;
pub const SNIPPET_LINES: usize = 4;
pub const SNIPPET_COLS: usize = 200;
pub const PROMPT_MAX: usize = 6000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentSide {
    New,
    Old,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffComment {
    pub id: String,
    pub path: String,
    pub side: CommentSide,
    pub from: i64,
    pub to: i64,
    pub code: String,
    pub text: String,
    pub stale: bool,
    pub at: f64,
}

pub type Lines = BTreeMap<i64, String>;

pub fn side_lines(file: &DiffFile, side: CommentSide) -> Lines {
    let mut out = Lines::new();
    for h in &file.hunks {
        for l in &h.lines {
            match (side, l.kind) {
                (CommentSide::New, LineType::Add | LineType::Ctx) => {
                    if let Some(n) = l.new {
                        out.insert(n, l.text.clone());
                    }
                }
                (CommentSide::Old, LineType::Del | LineType::Ctx) => {
                    if let Some(n) = l.old {
                        out.insert(n, l.text.clone());
                    }
                }
                _ => {}
            }
        }
    }
    out
}

pub fn norm_range(a: i64, b: i64) -> (i64, i64) {
    if a <= b { (a, b) } else { (b, a) }
}

fn clip(s: &str) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    if units.len() > SNIPPET_COLS {
        format!("{}…", String::from_utf16_lossy(&units[..SNIPPET_COLS]))
    } else {
        s.to_string()
    }
}

fn snippet_from(lines: &Lines, from: i64, to: i64) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    let mut n = from;
    while n <= to {
        let text = lines.get(&n)?;
        if out.len() < SNIPPET_LINES {
            out.push(clip(text));
        }
        n += 1;
    }
    if to - from + 1 > SNIPPET_LINES as i64 {
        out.push("…".into());
    }
    Some(out.join("\n"))
}

pub fn snippet_of(file: &DiffFile, side: CommentSide, from: i64, to: i64) -> String {
    snippet_from(&side_lines(file, side), from, to).unwrap_or_default()
}

pub fn range_label(path: &str, from: i64, to: i64) -> String {
    if from == to { format!("{path}:{from}") } else { format!("{path}:{from}-{to}") }
}

pub fn add_comment(list: &[DiffComment], c: DiffComment) -> Vec<DiffComment> {
    let mut next = list.to_vec();
    next.push(c);
    if next.len() > COMMENTS_MAX {
        next.drain(..next.len() - COMMENTS_MAX);
    }
    next
}

pub fn reconcile(list: &[DiffComment], path: &str, file: &DiffFile) -> Option<Vec<DiffComment>> {
    if !list.iter().any(|c| c.path == path) {
        return None;
    }
    let mut by_side: BTreeMap<u8, Lines> = BTreeMap::new();
    let mut changed = false;
    let next: Vec<DiffComment> = list
        .iter()
        .map(|c| {
            if c.path != path || c.code.is_empty() {
                return c.clone();
            }
            let key = u8::from(c.side == CommentSide::Old);
            let lines = by_side.entry(key).or_insert_with(|| side_lines(file, c.side));
            let now = snippet_from(lines, c.from, c.to);
            if now.as_deref() == Some(c.code.as_str()) {
                if !c.stale {
                    return c.clone();
                }
                changed = true;
                return DiffComment { stale: false, ..c.clone() };
            }
            let span = c.to - c.from;
            let mut hits: Vec<i64> = Vec::new();
            for start in lines.keys() {
                if *start != c.from && snippet_from(lines, *start, *start + span).as_deref() == Some(c.code.as_str()) {
                    hits.push(*start);
                }
                if hits.len() > 1 {
                    break;
                }
            }
            if hits.len() == 1 {
                changed = true;
                return DiffComment { from: hits[0], to: hits[0] + span, stale: false, ..c.clone() };
            }
            if now.is_none() || c.stale {
                return c.clone();
            }
            changed = true;
            DiffComment { stale: true, ..c.clone() }
        })
        .collect();
    changed.then_some(next)
}

pub fn parse_comments(raw: Option<&str>) -> Vec<DiffComment> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(data)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let mut out: Vec<DiffComment> = Vec::new();
    for v in &data {
        let Some(c) = v.as_object() else { continue };
        let (Some(id), Some(path), Some(text)) = (c.get("id").and_then(Value::as_str), c.get("path").and_then(Value::as_str), c.get("text").and_then(Value::as_str)) else { continue };
        let int = |k: &str| c.get(k).and_then(Value::as_f64).filter(|n| n.is_finite() && n.fract() == 0.0);
        let (Some(from), Some(to)) = (int("from"), int("to")) else { continue };
        if from < 1.0 {
            continue;
        }
        let (from, to) = norm_range(from as i64, to as i64);
        out.push(DiffComment {
            id: id.to_string(),
            path: path.to_string(),
            side: if c.get("side").and_then(Value::as_str) == Some("old") { CommentSide::Old } else { CommentSide::New },
            from,
            to,
            code: c.get("code").and_then(Value::as_str).unwrap_or("").to_string(),
            text: text.to_string(),
            stale: c.get("stale") == Some(&Value::Bool(true)),
            at: c.get("at").and_then(Value::as_f64).unwrap_or(0.0),
        });
    }
    if out.len() > COMMENTS_MAX {
        out.drain(..out.len() - COMMENTS_MAX);
    }
    out
}

pub fn has_text(c: &DiffComment) -> bool {
    !js_trim(&c.text).is_empty()
}
