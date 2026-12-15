use serde::Serialize;
use serde_json::Value;

use super::super::layout::leaves;
use super::super::model::{PaneKind, Tab};
use super::super::persist::LastWorkspace;
use super::agent::SessionTarget;
use super::{WorkspaceModel, WsOut};
use crate::shortcuts::mru_order;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchRequest {
    pub id: u64,
    pub query: Value,
    pub root: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastProject {
    pub key: String,
    pub cwd: Option<String>,
    pub sessions: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedState {
    Gone,
    Wait,
    Typed,
}

fn last_tab_project(snap: &LastWorkspace, tab: &Tab) -> Option<String> {
    let first = leaves(&tab.root).into_iter().next();
    tab.project.clone().or_else(|| snap.panes.iter().find(|p| Some(&p.key) == first.as_ref()).and_then(|p| p.cwd.clone()))
}

pub fn last_projects_of(snap: &LastWorkspace) -> Vec<LastProject> {
    let mut out: Vec<LastProject> = Vec::new();
    for tab in &snap.tabs {
        let cwd = last_tab_project(snap, tab);
        let key = cwd.clone().unwrap_or_default();
        let at = match out.iter().position(|e| e.key == key) {
            Some(i) => i,
            None => {
                out.push(LastProject { key, cwd, sessions: 0 });
                out.len() - 1
            }
        };
        for k in leaves(&tab.root) {
            if snap.panes.iter().any(|p| p.key == k && matches!(p.kind, None | Some(PaneKind::Term))) {
                out[at].sessions += 1;
            }
        }
    }
    out
}

impl WorkspaceModel {
    pub fn request_search(&mut self, query: Value, root: Option<String>) {
        self.requests.seq += 1;
        self.extras.search = Some(SearchRequest { id: self.requests.seq, query, root });
    }

    pub fn search_request(&self) -> Option<&SearchRequest> {
        self.extras.search.as_ref()
    }

    pub fn take_search(&mut self) -> Option<SearchRequest> {
        self.extras.search.take()
    }

    pub fn touch(&mut self, key: &str, at: f64) {
        match self.extras.last_seen.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = at,
            None => self.extras.last_seen.push((key.to_string(), at)),
        }
    }

    pub fn last_seen(&self, key: &str) -> Option<f64> {
        self.extras.last_seen.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    pub fn recent_tabs(&self, scope: &[String]) -> Vec<String> {
        let keys: Vec<String> = if scope.is_empty() { self.tabs.iter().map(|t| t.key.clone()).collect() } else { scope.to_vec() };
        let current = self.active_tab().map(|i| self.tabs[i].key.clone());
        let stamp = |k: &str| {
            self.tabs.iter().find(|t| t.key == k).map_or(0.0, |t| leaves(&t.root).iter().map(|l| self.pane(l).and_then(|p| p.focused_at).unwrap_or(0.0)).fold(0.0, f64::max))
        };
        mru_order(&keys, current.as_deref(), stamp)
    }

    pub fn last_projects(&self) -> Vec<LastProject> {
        self.last.as_ref().map(last_projects_of).unwrap_or_default()
    }

    pub fn last_moved_dirs(&self) -> Vec<String> {
        self.last.as_ref().map(|l| l.panes.iter().filter(|p| p.home.is_some() && p.cwd.is_some()).filter_map(|p| p.cwd.clone()).collect()).unwrap_or_default()
    }

    pub fn dirty_panes(&self) -> Vec<String> {
        self.panes.iter().filter(|p| p.kind == Some(PaneKind::File) && p.dirty == Some(true)).map(|p| p.key.clone()).collect()
    }

    pub fn telegram_inbound(&mut self, project: &str, prompt: &str, target: &SessionTarget) -> WsOut {
        let t = SessionTarget { project: project.to_string(), ..target.clone() };
        self.send_prompt(&t, prompt)
    }

    pub fn telegram_keys(&mut self, project: &str, keys: &str, target: &SessionTarget) -> WsOut {
        let t = SessionTarget { project: project.to_string(), ..target.clone() };
        self.type_keys(&t, keys)
    }

    pub fn typed_state(&self, pane_key: &str) -> TypedState {
        match self.pane(pane_key) {
            None => TypedState::Gone,
            Some(p) if p.type_keys.as_deref().is_some_and(|s| !s.is_empty()) => TypedState::Wait,
            Some(_) => TypedState::Typed,
        }
    }

    pub fn give_up_typed(&mut self, pane_key: &str) {
        if let Some(p) = self.pane_mut(pane_key) {
            p.type_keys = None;
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Extras {
    pub search: Option<SearchRequest>,
    pub last_seen: Vec<(String, f64)>,
}
