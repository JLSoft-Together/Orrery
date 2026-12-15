use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::{cut_utf16, js_trim};
use crate::remote::ser_num;

pub const MAX_BOOKMARKS: usize = 300;
pub const MAX_RECENT: usize = 50;
pub const MAX_EDITS: usize = 50;
pub const MAX_TRAIL: usize = 100;
const TRAIL_NEAR: f64 = 5.0;
const EDIT_NEAR: f64 = 3.0;
const TEXT_MAX: usize = 160;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub path: String,
    #[serde(serialize_with = "ser_num")]
    pub line: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteSpot {
    pub path: String,
    #[serde(serialize_with = "ser_num")]
    pub line: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub text: String,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentFile {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trail {
    pub spots: Vec<Spot>,
    #[serde(serialize_with = "ser_num")]
    pub pos: f64,
}

fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

pub fn same_path(a: &str, b: &str) -> bool {
    norm(a) == norm(b)
}

pub fn snippet(line: &str) -> String {
    cut_utf16(js_trim(line), TEXT_MAX).to_string()
}

pub fn push_recent(list: &[RecentFile], file: RecentFile, cap: usize) -> Vec<RecentFile> {
    let mut out = vec![file.clone()];
    out.extend(list.iter().filter(|f| !same_path(&f.path, &file.path)).cloned());
    out.truncate(cap);
    out
}

pub fn toggle_spot(list: &[NoteSpot], spot: NoteSpot, cap: usize) -> Vec<NoteSpot> {
    if let Some(at) = list.iter().position(|b| b.line == spot.line && same_path(&b.path, &spot.path)) {
        return list.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, b)| b.clone()).collect();
    }
    let mut out = vec![spot];
    out.extend(list.iter().cloned());
    out.truncate(cap);
    out
}

pub fn merge_edit(list: &[NoteSpot], spot: NoteSpot, cap: usize) -> Vec<NoteSpot> {
    let mut out = vec![spot.clone()];
    out.extend(list.iter().filter(|e| !(same_path(&e.path, &spot.path) && (e.line - spot.line).abs() <= EDIT_NEAR)).cloned());
    out.truncate(cap);
    out
}

fn near(a: &Spot, b: &Spot) -> bool {
    same_path(&a.path, &b.path) && (a.line - b.line).abs() <= TRAIL_NEAR
}

fn pos_of(t: &Trail) -> usize {
    t.pos.max(0.0) as usize
}

fn last_n(mut spots: Vec<Spot>, cap: usize) -> Vec<Spot> {
    if spots.len() > cap {
        spots.drain(..spots.len() - cap);
    }
    spots
}

pub fn trail_visit(trail: &Trail, spot: Spot, cap: usize) -> Trail {
    let pos = pos_of(trail);
    if trail.spots.get(pos).is_some_and(|cur| near(cur, &spot)) {
        let mut spots = trail.spots.clone();
        spots[pos] = spot;
        return Trail { spots, pos: trail.pos };
    }
    let mut spots: Vec<Spot> = trail.spots.iter().take(pos + 1).cloned().collect();
    spots.push(spot);
    let spots = last_n(spots, cap);
    let pos = (spots.len() - 1) as f64;
    Trail { spots, pos }
}

pub fn trail_leave(trail: &Trail, spot: Spot, fresh: bool, cap: usize) -> Trail {
    let pos = pos_of(trail);
    let cur = trail.spots.get(pos);
    if !fresh || cur.is_none_or(|c| near(c, &spot)) {
        return trail_visit(trail, spot, cap);
    }
    let mut spots: Vec<Spot> = trail.spots.iter().take(pos + 1).cloned().collect();
    if pos > 0 && trail.spots.get(pos - 1).is_some_and(|p| near(p, &spot)) {
        spots[pos - 1] = spot;
        return Trail { spots, pos: trail.pos };
    }
    spots.insert(pos.min(spots.len()), spot);
    let spots = last_n(spots, cap);
    let pos = (spots.len() - 1) as f64;
    Trail { spots, pos }
}

pub fn trail_step(trail: &Trail, step: i32) -> Option<Trail> {
    let pos = trail.pos + f64::from(step);
    (pos >= 0.0 && pos < trail.spots.len() as f64).then(|| Trail { spots: trail.spots.clone(), pos })
}

fn text_field<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

pub fn clean_spots(raw: &Value, cap: usize) -> Vec<NoteSpot> {
    let Some(list) = raw.as_array() else { return Vec::new() };
    list.iter()
        .filter_map(|s| {
            let path = text_field(s, "path")?;
            let line = s.get("line").and_then(Value::as_f64).filter(|l| l.fract() == 0.0 && *l > 0.0)?;
            let text = text_field(s, "text")?;
            let at = s.get("at").and_then(Value::as_f64)?;
            Some(NoteSpot { path: path.to_string(), line, text: snippet(text), at, cwd: text_field(s, "cwd").map(String::from) })
        })
        .take(cap)
        .collect()
}

pub fn clean_recent(raw: &Value) -> Vec<RecentFile> {
    let Some(list) = raw.as_array() else { return Vec::new() };
    list.iter()
        .filter_map(|s| Some(RecentFile { path: text_field(s, "path")?.to_string(), at: s.get("at").and_then(Value::as_f64)?, cwd: text_field(s, "cwd").map(String::from) }))
        .take(MAX_RECENT)
        .collect()
}
