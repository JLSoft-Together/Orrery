use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::query::{empty_filters, graph_mode, has_filters, to_query, GraphMode, LogFilters, LogQuery};
use super::refs::RefsOk;
use crate::collate::locale_compare;
use crate::derive::local::Zone;
use crate::git_view::same_path;
use crate::graph::{extend_graph, flat_rows, CommitLink, GraphRow, GraphState};

pub const DETAIL_CACHE: usize = 50;
pub const LOG_DEBOUNCE_MS: u64 = 250;
pub const REVEAL_MAX_PAGES: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogCommit {
    pub hash: String,
    #[serde(default)]
    pub parents: Vec<String>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub refs: String,
    #[serde(default)]
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LogPage {
    pub commits: Vec<LogCommit>,
    #[serde(default)]
    pub more: bool,
    #[serde(default)]
    pub injected: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum LogCmd {
    Refs { run: u64, path: String },
    Page { run: u64, root: String, query: LogQuery, append: bool },
    Commit { run: u64, root: String, hash: String },
    Watch { root: String },
    Unwatch { root: String },
    Debounce { ms: u64 },
    CancelDebounce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RefsGoal {
    Reload,
    Refresh { failed: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Reveal {
    hash: String,
    left: usize,
}

#[derive(Debug, Clone, Default)]
pub struct LogState {
    cwd: String,
    pub root: Option<String>,
    pub refs: Option<RefsOk>,
    pub error: Option<String>,
    pub page_error: Option<String>,
    pub filters: LogFilters,
    pub commits: Vec<LogCommit>,
    pub rows: Vec<GraphRow>,
    pub more: bool,
    pub loading: bool,
    pub loading_more: bool,
    pub selected: Option<String>,
    pub detail: Option<Value>,
    pub detail_loading: bool,
    known_authors: BTreeSet<String>,
    graph: GraphState,
    seq: u64,
    detail_seq: u64,
    refs_seq: u64,
    refs_goal: Vec<(u64, RefsGoal, String)>,
    signature: String,
    watched: Option<String>,
    git_rows: usize,
    cache: Vec<(String, Value)>,
    reveal: Option<Reveal>,
    disposed: bool,
    pub debounce_ms: u64,
    pub revealed: Option<bool>,
}

pub fn refs_signature(r: &RefsOk) -> String {
    json!([
        { "branch": r.head.branch, "hash": r.head.hash },
        r.local.iter().map(|l| json!([l.reference, l.hash, l.ahead, l.behind])).collect::<Vec<_>>(),
        r.remotes.iter().map(|g| g.refs.iter().map(|x| json!([x.reference, x.hash])).collect::<Vec<_>>()).collect::<Vec<_>>(),
        r.tags.iter().map(|t| json!([t.reference, t.hash])).collect::<Vec<_>>(),
    ])
    .to_string()
}

impl LogState {
    pub fn new(cwd: &str, debounce_ms: u64) -> (LogState, Vec<LogCmd>) {
        let mut s = LogState { cwd: cwd.to_string(), loading: true, debounce_ms, filters: empty_filters(), ..LogState::default() };
        let cmds = s.reload();
        (s, cmds)
    }

    pub fn mode(&self) -> GraphMode {
        graph_mode(&self.filters)
    }

    pub fn authors(&self) -> Vec<String> {
        let mut v: Vec<String> = self.known_authors.iter().cloned().collect();
        v.sort_by(|a, b| locale_compare(a, b));
        v
    }

    fn load_refs(&mut self, goal: RefsGoal) -> Vec<LogCmd> {
        self.refs_seq += 1;
        let path = self.root.clone().unwrap_or_else(|| self.cwd.clone());
        let before = self.signature.clone();
        self.refs_goal.push((self.refs_seq, goal, before));
        vec![LogCmd::Refs { run: self.refs_seq, path }]
    }

    pub fn reload(&mut self) -> Vec<LogCmd> {
        self.load_refs(RefsGoal::Reload)
    }

    pub fn refresh_if_moved(&mut self) -> Vec<LogCmd> {
        let failed = self.error.is_some() || self.page_error.is_some();
        self.load_refs(RefsGoal::Refresh { failed })
    }

    pub fn on_refs(&mut self, run: u64, res: Result<RefsOk, String>, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        let Some(at) = self.refs_goal.iter().position(|(r, _, _)| *r == run) else {
            return Vec::new();
        };
        let (_, goal, before) = self.refs_goal.remove(at);
        if self.disposed || run != self.refs_seq {
            return Vec::new();
        }
        let mut cmds = Vec::new();
        match res {
            Err(e) => {
                self.error = Some(e);
                if self.commits.is_empty() {
                    self.refs = None;
                }
                if goal == RefsGoal::Reload {
                    self.loading = false;
                }
            }
            Ok(r) => {
                self.error = None;
                self.signature = refs_signature(&r);
                let root = r.root.clone();
                self.refs = Some(r);
                if self.root.as_deref() != Some(root.as_str()) {
                    self.root = Some(root.clone());
                    cmds.extend(self.watch_root(&root));
                }
                match goal {
                    RefsGoal::Reload => cmds.extend(self.first_page(now_ms, zone)),
                    RefsGoal::Refresh { failed } => {
                        if self.signature != before || failed {
                            self.cache.clear();
                            cmds.extend(self.first_page(now_ms, zone));
                        }
                    }
                }
            }
        }
        cmds
    }

    fn watch_root(&mut self, r: &str) -> Vec<LogCmd> {
        if self.disposed || self.watched.as_deref() == Some(r) {
            return Vec::new();
        }
        let mut cmds = Vec::new();
        if let Some(w) = self.watched.take() {
            cmds.push(LogCmd::Unwatch { root: w });
        }
        self.watched = Some(r.to_string());
        cmds.push(LogCmd::Watch { root: r.to_string() });
        cmds
    }

    fn first_page(&mut self, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        self.seq += 1;
        let Some(root) = self.root.clone() else {
            return Vec::new();
        };
        self.loading = true;
        vec![LogCmd::Page { run: self.seq, root, query: to_query(&self.filters, now_ms, 0, zone), append: false }]
    }

    fn apply_page(&mut self, list: Vec<LogCommit>, append: bool) {
        if self.mode() == GraphMode::Graph {
            let links: Vec<CommitLink> = list.iter().map(|c| CommitLink { hash: c.hash.clone(), parents: c.parents.clone() }).collect();
            let base = if append { self.graph.clone() } else { GraphState::default() };
            let next = extend_graph(&base, &links);
            self.graph = next.state;
            if append {
                self.rows.extend(next.rows);
            } else {
                self.rows = next.rows;
            }
        } else {
            self.graph = GraphState::default();
            if append {
                self.rows.extend(flat_rows(list.len()));
            } else {
                self.rows = flat_rows(list.len());
            }
        }
        for c in &list {
            self.known_authors.insert(c.author.clone());
        }
        if append {
            self.commits.extend(list);
        } else {
            self.commits = list;
        }
    }

    fn listed(&self, hash: &str) -> bool {
        self.commits.iter().any(|c| c.hash == hash)
    }

    pub fn on_page(&mut self, run: u64, append: bool, res: Result<LogPage, String>, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        if append {
            return self.on_more(run, res, now_ms, zone);
        }
        if self.disposed {
            return Vec::new();
        }
        if run != self.seq {
            return self.step_reveal(now_ms, zone);
        }
        self.loading = false;
        let mut cmds = Vec::new();
        match res {
            Err(e) => {
                self.page_error = Some(e);
                self.git_rows = 0;
                self.apply_page(Vec::new(), false);
                self.more = false;
            }
            Ok(page) => {
                self.page_error = None;
                self.git_rows = page.commits.len().saturating_sub(page.injected.unwrap_or(0));
                let first = page.commits.first().map(|c| c.hash.clone());
                let keep = self.selected.as_ref().is_some_and(|s| page.commits.iter().any(|c| c.hash == *s));
                self.more = page.more;
                self.apply_page(page.commits, false);
                if !keep {
                    cmds.extend(self.select(first));
                }
            }
        }
        cmds.extend(self.step_reveal(now_ms, zone));
        cmds
    }

    pub fn load_more(&mut self, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        let Some(root) = self.root.clone() else {
            return Vec::new();
        };
        if !self.more || self.loading_more || self.loading {
            return Vec::new();
        }
        self.loading_more = true;
        vec![LogCmd::Page { run: self.seq, root, query: to_query(&self.filters, now_ms, self.git_rows as i64, zone), append: true }]
    }

    fn on_more(&mut self, run: u64, res: Result<LogPage, String>, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        self.loading_more = false;
        if self.disposed {
            return Vec::new();
        }
        if run != self.seq {
            return self.step_reveal(now_ms, zone);
        }
        match res {
            Err(_) => {
                self.more = false;
                self.step_reveal(now_ms, zone)
            }
            Ok(page) => {
                self.git_rows += page.commits.len();
                let seen: BTreeSet<String> = self.commits.iter().map(|c| c.hash.clone()).collect();
                let fresh: Vec<LogCommit> = page.commits.into_iter().filter(|c| !seen.contains(&c.hash)).collect();
                self.apply_page(fresh, true);
                self.more = page.more;
                self.step_reveal(now_ms, zone)
            }
        }
    }

    pub fn select(&mut self, hash: Option<String>) -> Vec<LogCmd> {
        self.selected = hash.clone();
        self.detail_seq += 1;
        let (Some(hash), Some(root)) = (hash, self.root.clone()) else {
            self.detail = None;
            self.detail_loading = false;
            return Vec::new();
        };
        if let Some(i) = self.cache.iter().position(|(h, _)| *h == hash) {
            let hit = self.cache.remove(i);
            self.detail = Some(hit.1.clone());
            self.cache.push(hit);
            self.detail_loading = false;
            return Vec::new();
        }
        self.detail = None;
        self.detail_loading = true;
        vec![LogCmd::Commit { run: self.detail_seq, root, hash }]
    }

    pub fn on_commit(&mut self, run: u64, hash: &str, res: Value) -> Vec<LogCmd> {
        if run != self.detail_seq {
            return Vec::new();
        }
        self.detail_loading = false;
        let ok = res.get("ok").and_then(Value::as_bool).unwrap_or(false);
        let unavailable = res.get("error").and_then(Value::as_str) == Some("unavailable");
        if ok || !unavailable {
            if ok {
                self.cache.retain(|(h, _)| h != hash);
                self.cache.push((hash.to_string(), res.clone()));
                if self.cache.len() > DETAIL_CACHE {
                    self.cache.remove(0);
                }
            }
            self.detail = Some(res);
        } else {
            self.detail = None;
        }
        Vec::new()
    }

    pub fn set_filters(&mut self, patch: &serde_json::Map<String, Value>) -> Vec<LogCmd> {
        let mut cur = serde_json::to_value(&self.filters).unwrap_or(Value::Null);
        if let Value::Object(o) = &mut cur {
            if patch.contains_key("branch") && !patch.contains_key("notRef") {
                o.insert("notRef".into(), Value::Null);
            }
            for (k, v) in patch {
                o.insert(k.clone(), v.clone());
            }
        }
        if let Ok(f) = serde_json::from_value(cur) {
            self.filters = f;
        }
        self.filters_changed()
    }

    fn filters_changed(&mut self) -> Vec<LogCmd> {
        self.seq += 1;
        vec![LogCmd::CancelDebounce, LogCmd::Debounce { ms: self.debounce_ms }]
    }

    pub fn debounce_fired(&mut self, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        self.first_page(now_ms, zone)
    }

    pub fn reveal(&mut self, hash: &str, max_pages: usize, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        self.reveal = Some(Reveal { hash: hash.to_string(), left: max_pages + 1 });
        self.revealed = None;
        if !self.listed(hash) && has_filters(&self.filters) {
            self.filters = empty_filters();
            self.seq += 1;
            let mut cmds = vec![LogCmd::CancelDebounce];
            let page = self.first_page(now_ms, zone);
            if page.is_empty() {
                self.reveal = None;
                self.revealed = Some(false);
            }
            cmds.extend(page);
            return cmds;
        }
        self.step_reveal(now_ms, zone)
    }

    pub fn revealing(&self) -> bool {
        self.reveal.is_some()
    }

    fn step_reveal(&mut self, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        let Some(mut rv) = self.reveal.take() else {
            return Vec::new();
        };
        if rv.left == 0 {
            self.revealed = Some(false);
            return Vec::new();
        }
        rv.left -= 1;
        if self.listed(&rv.hash) {
            self.revealed = Some(true);
            return self.select(Some(rv.hash));
        }
        if !self.more || self.loading || self.loading_more {
            self.revealed = Some(false);
            return Vec::new();
        }
        let cmds = self.load_more(now_ms, zone);
        if cmds.is_empty() {
            self.revealed = Some(false);
        } else {
            self.reveal = Some(rv);
        }
        cmds
    }

    pub fn changes_updated(&mut self, root: &str, active: bool, is_mac: bool) -> Vec<LogCmd> {
        match &self.root {
            Some(r) if active && same_path(root, r, is_mac) => self.refresh_if_moved(),
            _ => Vec::new(),
        }
    }

    pub fn set_cwd(&mut self, cwd: &str) -> Vec<LogCmd> {
        self.cwd = cwd.to_string();
        self.seq += 1;
        self.detail_seq += 1;
        self.root = None;
        self.cache.clear();
        self.graph = GraphState::default();
        self.signature.clear();
        self.error = None;
        self.page_error = None;
        self.known_authors.clear();
        self.git_rows = 0;
        self.commits.clear();
        self.rows.clear();
        self.more = false;
        self.loading_more = false;
        self.selected = None;
        self.detail = None;
        self.detail_loading = false;
        self.loading = true;
        self.reveal = None;
        self.reload()
    }

    pub fn dispose(&mut self) -> Vec<LogCmd> {
        self.disposed = true;
        self.seq += 1;
        self.detail_seq += 1;
        self.refs_seq += 1;
        self.reveal = None;
        let mut cmds = vec![LogCmd::CancelDebounce];
        if let Some(w) = self.watched.take() {
            cmds.push(LogCmd::Unwatch { root: w });
        }
        cmds
    }
}
