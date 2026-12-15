use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};

use super::touches::{TouchSpan, TURN_FALLBACK_MS, TURN_SLACK_MS};
use crate::entities::parse_ms;
use crate::git_view::changes::{absolute_in, ChangeEntry};
use crate::remote::{num_value, ser_num, ser_opt_num};

pub const MAX_TURN_PATHS: usize = 2000;
pub const UNKNOWN_FILTER: &str = "~unknown";
pub const TURN_EDITS_KEY: &str = "ccm.turnEdits";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PathSet {
    order: Vec<String>,
    seen: HashSet<String>,
}

impl PathSet {
    pub fn insert(&mut self, p: String) -> bool {
        if self.seen.contains(&p) {
            return false;
        }
        self.seen.insert(p.clone());
        self.order.push(p);
        true
    }

    pub fn contains(&self, p: &str) -> bool {
        self.seen.contains(p)
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.order.iter()
    }
}

impl FromIterator<String> for PathSet {
    fn from_iter<I: IntoIterator<Item = String>>(it: I) -> Self {
        let mut s = PathSet::default();
        for p in it {
            s.insert(p);
        }
        s
    }
}

impl Serialize for PathSet {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.order.serialize(s)
    }
}

impl<'de> Deserialize<'de> for PathSet {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Vec::<String>::deserialize(d)?.into_iter().collect())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnEdits {
    pub terminal_id: String,
    pub name: String,
    #[serde(serialize_with = "ser_num")]
    pub turn_start: f64,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub turn_end: Option<f64>,
    pub paths: PathSet,
}

pub fn turn_start_of(turn_start: Option<f64>, at: f64) -> f64 {
    turn_start.unwrap_or(at - TURN_FALLBACK_MS)
}

pub fn edit_paths(spans: &[TouchSpan], from: f64, to: Option<f64>, key_of: &dyn Fn(&str) -> String) -> PathSet {
    let mut out = PathSet::default();
    for s in spans {
        let Some(path) = s.path.as_deref().filter(|p| !p.is_empty()) else { continue };
        if s.access.as_deref() != Some("edit") {
            continue;
        }
        let at = parse_ms(&s.start);
        if at.is_nan() || at < from - TURN_SLACK_MS || to.is_some_and(|t| at > t + TURN_SLACK_MS) {
            continue;
        }
        out.insert(key_of(path));
    }
    out
}

pub fn add_paths<'a>(turn: &TurnEdits, paths: impl IntoIterator<Item = &'a String>, max: usize) -> TurnEdits {
    let mut next = turn.clone();
    for p in paths {
        if next.paths.contains(p) || next.paths.len() >= max {
            continue;
        }
        next.paths.insert(p.clone());
    }
    next
}

pub fn merge_turn(old: Option<&TurnEdits>, next: &TurnEdits, max: usize) -> TurnEdits {
    let Some(old) = old else { return next.clone() };
    let name = if next.name.is_empty() { old.name.clone() } else { next.name.clone() };
    let base = TurnEdits { name, ..old.clone() };
    let mut merged = add_paths(&base, next.paths.iter(), max);
    merged.turn_start = old.turn_start.min(next.turn_start);
    let end = old.turn_end.unwrap_or(0.0).max(next.turn_end.unwrap_or(0.0));
    merged.turn_end = (end != 0.0 && !end.is_nan()).then_some(end);
    merged
}

pub trait EntryPaths {
    fn entry_path(&self) -> &str;
    fn entry_orig_path(&self) -> Option<&str>;
}

impl EntryPaths for ChangeEntry {
    fn entry_path(&self) -> &str {
        &self.path
    }

    fn entry_orig_path(&self) -> Option<&str> {
        self.orig_path.as_deref().filter(|p| !p.is_empty())
    }
}

impl EntryPaths for Value {
    fn entry_path(&self) -> &str {
        self.get("path").and_then(Value::as_str).unwrap_or("")
    }

    fn entry_orig_path(&self) -> Option<&str> {
        self.get("origPath").and_then(Value::as_str).filter(|p| !p.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionGroup<E> {
    pub terminal_id: String,
    pub name: String,
    pub entries: Vec<E>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnSplit<E> {
    pub sessions: Vec<SessionGroup<E>>,
    pub unknown: Vec<E>,
    pub owners: BTreeMap<String, Vec<String>>,
}

pub fn split_by_session<E: EntryPaths + Clone>(root: &str, entries: &[E], turns: &[TurnEdits], key_of: &dyn Fn(&str) -> String) -> TurnSplit<E> {
    let mut sessions: Vec<SessionGroup<E>> = Vec::new();
    let mut owners = BTreeMap::new();
    let mut unknown = Vec::new();
    for e in entries {
        let mut keys = vec![key_of(&absolute_in(root, e.entry_path()))];
        if let Some(o) = e.entry_orig_path() {
            keys.push(key_of(&absolute_in(root, o)));
        }
        let mut ids = Vec::new();
        for turn in turns {
            if !keys.iter().any(|k| turn.paths.contains(k)) {
                continue;
            }
            ids.push(turn.terminal_id.clone());
            match sessions.iter_mut().find(|g| g.terminal_id == turn.terminal_id) {
                Some(g) => g.entries.push(e.clone()),
                None => sessions.push(SessionGroup { terminal_id: turn.terminal_id.clone(), name: turn.name.clone(), entries: vec![e.clone()] }),
            }
        }
        if ids.is_empty() {
            unknown.push(e.clone());
        } else {
            owners.insert(e.entry_path().to_string(), ids);
        }
    }
    TurnSplit { sessions, unknown, owners }
}

pub fn filter_entries<E: Clone>(split: &TurnSplit<E>, entries: &[E], filter: Option<&str>) -> Vec<E> {
    match filter.filter(|f| !f.is_empty()) {
        None => entries.to_vec(),
        Some(UNKNOWN_FILTER) => split.unknown.clone(),
        Some(f) => split.sessions.iter().find(|s| s.terminal_id == f).map_or_else(|| entries.to_vec(), |s| s.entries.clone()),
    }
}

pub fn valid_filter<E>(split: &TurnSplit<E>, filter: Option<&str>) -> Option<String> {
    let f = filter.filter(|f| !f.is_empty())?;
    let ok = if f == UNKNOWN_FILTER { !split.unknown.is_empty() } else { split.sessions.iter().any(|s| s.terminal_id == f) };
    ok.then(|| f.to_string())
}

fn saved(t: &TurnEdits) -> Value {
    let mut o = json!({ "terminalId": t.terminal_id, "name": t.name, "turnStart": num_value(t.turn_start) });
    if let Some(end) = t.turn_end {
        o["turnEnd"] = num_value(end);
    }
    o["paths"] = json!(t.paths.order);
    o
}

pub fn serialize_turns(current: &[TurnEdits], last: &[TurnEdits]) -> String {
    let v = json!({ "v": 1, "current": current.iter().map(saved).collect::<Vec<_>>(), "last": last.iter().map(saved).collect::<Vec<_>>() });
    serde_json::to_string(&v).unwrap_or_default()
}

fn from_saved(x: &Value) -> Option<TurnEdits> {
    let terminal_id = x.get("terminalId")?.as_str()?.to_string();
    let turn_start = x.get("turnStart")?.as_f64()?;
    let paths = x.get("paths")?.as_array()?;
    Some(TurnEdits {
        terminal_id,
        name: x.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
        turn_start,
        turn_end: x.get("turnEnd").and_then(Value::as_f64),
        paths: paths.iter().filter_map(|p| p.as_str().map(String::from)).take(MAX_TURN_PATHS).collect(),
    })
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct SavedTurns {
    pub current: Vec<TurnEdits>,
    pub last: Vec<TurnEdits>,
}

pub fn parse_turns(raw: Option<&str>) -> SavedTurns {
    let Some(data) = raw.filter(|r| !r.is_empty()).and_then(|r| serde_json::from_str::<Value>(r).ok()) else { return SavedTurns::default() };
    if data.get("v").and_then(Value::as_f64) != Some(1.0) {
        return SavedTurns::default();
    }
    let list = |k: &str| -> Vec<TurnEdits> { data.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(from_saved).collect()).unwrap_or_default() };
    SavedTurns { current: list("current"), last: list("last") }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnEdge {
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub turn_start: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub idle_since: Option<f64>,
    pub working: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeTerminal {
    pub id: String,
    pub status: String,
}

pub fn edge_signature(list: &[EdgeTerminal]) -> String {
    list.iter().map(|t| format!("{}:{}", t.id, u8::from(t.status == "working"))).collect::<Vec<_>>().join("|")
}

pub fn step_edges(prev: &BTreeMap<String, TurnEdge>, list: &[EdgeTerminal], at: f64) -> BTreeMap<String, TurnEdge> {
    let mut next = BTreeMap::new();
    for t in list {
        let was = prev.get(&t.id);
        let edge = if t.status == "working" {
            let turn_start = match was {
                None => None,
                Some(w) if w.working => w.turn_start,
                Some(_) => Some(at),
            };
            TurnEdge { working: true, turn_start, idle_since: None }
        } else {
            match was {
                Some(w) if w.working => TurnEdge { working: false, turn_start: w.turn_start, idle_since: Some(at) },
                Some(w) => *w,
                None => TurnEdge { working: false, turn_start: None, idle_since: None },
            }
        };
        next.insert(t.id.clone(), edge);
    }
    next
}
