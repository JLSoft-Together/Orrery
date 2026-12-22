use crate::vm::channels::{self, Channels};
use crate::vm::prefs_store;
use gpui::{App, AppContext, Global};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use term_core::history::CmdEntry;

pub const LIST: &str = "ccm:cmdhist-list";
pub const ADD: &str = "ccm:cmdhist-add";
pub const REMOVE: &str = "ccm:cmdhist-remove";
pub const MAX_ROWS: usize = 200;
pub const MAX_TOMBS: usize = 400;
pub const MAX_PROJECTS: usize = 40;
const MAX_PROJECT_LEN: usize = 4096;

pub type Tombs = BTreeMap<String, Vec<u64>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistItem {
    pub cmd: String,
    pub raw: String,
    pub code: i64,
    pub ms: u64,
    pub at: u64,
}

pub fn agent_inside(terminals: &[crate::vm::dto::Terminal], pid: Option<u32>) -> bool {
    pid.is_some_and(|p| terminals.iter().any(|t| t.ended_at.is_none() && t.provider.is_some() && t.pids().contains(&p)))
}

pub fn project_of(cwd: Option<&str>) -> Option<String> {
    cwd.filter(|c| c.len() <= MAX_PROJECT_LEN && std::path::Path::new(c).is_absolute()).map(str::to_owned)
}

pub fn mask(text: &str) -> String {
    core_vm::text::mask_secrets(text, "", "")
}

pub fn parse(reply: &Value) -> Vec<HistItem> {
    let Some(list) = reply.as_array() else { return Vec::new() };
    list.iter()
        .filter_map(|v| {
            let raw = v.get("cmd")?.as_str()?;
            let at = v.get("at")?.as_u64()?;
            let cmd = mask(raw).trim().to_owned();
            (!cmd.is_empty()).then(|| HistItem { cmd, raw: raw.to_owned(), code: v.get("code").and_then(Value::as_i64).unwrap_or(0), ms: v.get("ms").and_then(Value::as_u64).unwrap_or(0), at })
        })
        .take(MAX_ROWS)
        .collect()
}

pub fn filter(items: &[HistItem], query: &str) -> Vec<usize> {
    let tokens: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_owned).collect();
    items
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let hay = e.cmd.to_lowercase();
            tokens.iter().all(|t| hay.contains(t.as_str()))
        })
        .map(|(i, _)| i)
        .collect()
}

pub fn step(selected: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (selected as isize + delta).rem_euclid(count as isize) as usize
}

pub fn one_line(cmd: &str) -> String {
    cmd.split(['\n', '\r']).map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    seen: HashSet<u64>,
    floor: u64,
    newest_at: u64,
    newest_cmd: String,
}

impl Known {
    pub fn from_stored(stored: &[HistItem]) -> Known {
        let newest = stored.iter().max_by_key(|e| e.at);
        Known {
            seen: stored.iter().map(|e| e.at).collect(),
            floor: if stored.len() >= MAX_ROWS { stored.iter().map(|e| e.at).min().unwrap_or(0) } else { 0 },
            newest_at: newest.map_or(0, |e| e.at),
            newest_cmd: newest.map(|e| e.raw.trim().to_owned()).unwrap_or_default(),
        }
    }

    pub fn fresh(&mut self, removed: &HashSet<u64>, entries: &[CmdEntry]) -> Vec<CmdEntry> {
        let mut sorted: Vec<&CmdEntry> = entries.iter().collect();
        sorted.sort_by_key(|e| e.at);
        let mut out = Vec::new();
        for e in sorted {
            let text = e.cmd.trim();
            if text.is_empty() || e.at < self.floor || self.seen.contains(&e.at) || removed.contains(&e.at) {
                continue;
            }
            self.seen.insert(e.at);
            if e.at < self.newest_at && text == self.newest_cmd {
                continue;
            }
            if e.at >= self.newest_at {
                self.newest_at = e.at;
                self.newest_cmd = text.to_owned();
            }
            out.push(e.clone());
        }
        out
    }
}

pub fn add_tomb(tombs: &mut Tombs, project: &str, at: u64) {
    let list = tombs.entry(project.to_owned()).or_default();
    if !list.contains(&at) {
        list.push(at);
        let extra = list.len().saturating_sub(MAX_TOMBS);
        list.drain(..extra);
    }
    while tombs.len() > MAX_PROJECTS {
        let Some(drop) = tombs.keys().find(|k| k.as_str() != project).cloned() else { break };
        tombs.remove(&drop);
    }
}

#[derive(Default)]
pub struct Recorder {
    known: Mutex<HashMap<String, Known>>,
    tombs: Mutex<Tombs>,
}

impl Recorder {
    pub fn new(tombs: Tombs) -> Recorder {
        Recorder { known: Mutex::default(), tombs: Mutex::new(tombs) }
    }

    pub fn forget(&self, project: &str, at: u64) -> Tombs {
        let mut t = self.tombs.lock();
        add_tomb(&mut t, project, at);
        t.clone()
    }

    pub fn record(&self, hub: &dyn Channels, project: &str, entries: &[CmdEntry]) {
        let mut known = self.known.lock();
        if !known.contains_key(project) {
            let Ok(reply) = hub.call(LIST, &[json!(project)]) else { return };
            known.insert(project.to_owned(), Known::from_stored(&parse(&reply)));
        }
        let removed: HashSet<u64> = self.tombs.lock().get(project).map(|l| l.iter().copied().collect()).unwrap_or_default();
        let Some(state) = known.get_mut(project) else { return };
        for e in state.fresh(&removed, entries) {
            let _ = hub.call(ADD, &[json!(project), json!({"cmd": e.cmd, "code": e.code, "ms": e.ms, "at": e.at})]);
        }
    }
}

#[derive(Clone)]
struct Shared(Arc<Recorder>);

impl Global for Shared {}

pub fn recorder(cx: &mut App) -> Arc<Recorder> {
    if let Some(s) = cx.try_global::<Shared>() {
        return s.0.clone();
    }
    let tombs = prefs_store::try_get(cx).map(|p| p.cmd_removed.clone()).unwrap_or_default();
    let r = Arc::new(Recorder::new(tombs));
    cx.set_global(Shared(r.clone()));
    r
}

pub fn record(cwd: Option<&str>, entries: Vec<CmdEntry>, cx: &mut App) {
    let Some(project) = project_of(cwd) else { return };
    if entries.is_empty() {
        return;
    }
    let (rec, hub) = (recorder(cx), channels::hub(cx));
    cx.background_spawn(async move { rec.record(hub.as_ref(), &project, &entries) }).detach();
}

pub fn forget(project: &str, at: u64, cx: &mut App) {
    let tombs = recorder(cx).forget(project, at);
    prefs_store::update(cx, |p| p.cmd_removed = tombs);
}
