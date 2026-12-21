use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use serde_json::Value;

pub const MODES: [&str; 2] = ["type", "month"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub path: String,
    pub label: String,
    pub ok: bool,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub id: String,
    pub source: String,
    pub items: Vec<Item>,
    pub skipped: usize,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub id: String,
    pub at: f64,
    pub source: String,
    pub moved: f64,
    pub bytes: f64,
    pub undone: bool,
    pub auto: bool,
}

pub fn parse_sources(v: &Value) -> Vec<Source> {
    list_of(v, "sources").iter().filter_map(|s| Some(Source { path: str_of(s, "path")?.to_owned(), label: str_of(s, "label").unwrap_or("").to_owned(), ok: bool_of(s, "ok"), reason: str_of(s, "reason").map(str::to_owned) })).collect()
}

pub fn parse_runs(v: &Value) -> Vec<Run> {
    list_of(v, "runs")
        .iter()
        .filter_map(|r| Some(Run { id: str_of(r, "id")?.to_owned(), at: num_of(r, "at").unwrap_or(0.0), source: str_of(r, "source").unwrap_or("").to_owned(), moved: num_of(r, "moved").unwrap_or(0.0), bytes: num_of(r, "bytes").unwrap_or(0.0), undone: bool_of(r, "undone"), auto: bool_of(r, "auto") }))
        .collect()
}

pub fn parse_plan(v: &Value) -> Plan {
    Plan {
        id: str_of(v, "id").unwrap_or("").to_owned(),
        source: str_of(v, "source").unwrap_or("").to_owned(),
        items: list_of(v, "items").iter().filter_map(|i| Some(Item { id: str_of(i, "id")?.to_owned(), name: str_of(i, "name").unwrap_or("").to_owned(), folder: str_of(i, "folder").unwrap_or("").to_owned(), size: num_of(i, "size").unwrap_or(0.0) })).collect(),
        skipped: list_of(v, "skipped").len(),
        error: str_of(v, "error").map(str::to_owned),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReplyKind {
    Plan,
    State,
    Failure,
    Other,
}

pub fn reply_kind(v: &Value) -> ReplyKind {
    let state = v.get("state").unwrap_or(v);
    if state.get("settings").is_some() {
        ReplyKind::State
    } else if v.get("items").is_some() || (v.get("error").is_some() && v.get("id").is_some()) {
        ReplyKind::Plan
    } else if v.get("error").is_some() {
        ReplyKind::Failure
    } else {
        ReplyKind::Other
    }
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "unknown" => "disk.organize.err.unknown",
        "expired" => "disk.organize.err.expired",
        "empty" => "disk.organize.err.empty",
        "changed" => "disk.organize.err.changed",
        "missing" => "disk.organize.err.missing",
        "unreadable" => "disk.organize.err.unreadable",
        _ => "disk.organize.err.other",
    }
}
