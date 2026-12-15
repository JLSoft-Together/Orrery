mod action;
mod agent;
mod close;
mod compact_flow;
mod env;
mod groups;
mod layout_open;
mod load;
mod moves;
mod open;
mod extras;
mod place;
mod requests;
mod save;

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::clean::same_project;
use super::closed::ClosedEntry;
use super::layout::{group_nodes, groups_of, leaves, set_group_meta, settle_groups, GroupMetaPatch, LayoutNode};
use super::model::{primary_pane_key, Pane, Tab};
use super::persist::LastWorkspace;

pub use action::{AgentPick, OpenResult, Reopened, ShownPane, WsAction, WsChanges, WsOut};
pub use agent::{SessionTarget, ShowSpec};
pub use load::WsStorage;
pub use env::{base36, DeepSeekGate, Namer, PendingAccount, PendingLaunch, SeqIds, WsEnv, WsIds, WsTerminal};
pub use layout_open::{LayoutGroup, LayoutPane, LayoutTab, OpenLayout};
pub use compact_flow::{CompactEnv, CompactNotice, CompactTick};
pub use extras::{last_projects_of, LastProject, SearchRequest, TypedState};
pub use requests::{Deferred, InsertRequest, RestartRequest};
pub use open::{OpenCaller, PaneSpec, Placement, SessionOpenInput, Source};

pub const RECENT_LIMIT: usize = 8;
pub const AGENT_VIEWERS_MAX: usize = 4;

type Baseline = (Vec<Pane>, Vec<Tab>, Option<String>);

pub struct WorkspaceModel {
    pub panes: Vec<Pane>,
    pub tabs: Vec<Tab>,
    pub active_key: Option<String>,
    pub last: Option<LastWorkspace>,
    pub recent_dirs: Vec<String>,
    pub preset: String,
    pub pending_close: Option<Vec<String>>,
    pub closed_stack: Vec<ClosedEntry>,
    pub pending_launch: Option<PendingLaunch>,
    pub pending_account: Option<PendingAccount>,
    pub pending_name: Option<String>,
    pub terminals: Vec<WsTerminal>,
    pub closed_namer: Option<Namer>,
    pub env: WsEnv,
    pending_quiet: bool,
    closed_seq: u64,
    dev_opened: BTreeMap<String, Vec<String>>,
    baseline: Baseline,
    writes: Vec<(String, String)>,
    wakes: Vec<String>,
    requests: requests::Requests,
    extras: extras::Extras,
}

impl WorkspaceModel {
    fn blank(env: WsEnv) -> WorkspaceModel {
        WorkspaceModel {
            panes: Vec::new(),
            tabs: Vec::new(),
            active_key: None,
            last: None,
            recent_dirs: Vec::new(),
            preset: "claude".into(),
            pending_close: None,
            closed_stack: Vec::new(),
            pending_launch: None,
            pending_account: None,
            pending_name: None,
            terminals: Vec::new(),
            closed_namer: None,
            env,
            pending_quiet: false,
            closed_seq: 0,
            dev_opened: BTreeMap::new(),
            baseline: (Vec::new(), Vec::new(), None),
            writes: Vec::new(),
            wakes: Vec::new(),
            requests: requests::Requests::default(),
            extras: extras::Extras::default(),
        }
    }

    pub fn now(&self) -> f64 {
        self.env.now
    }

    fn new_key(&mut self, prefix: char) -> String {
        let now = self.env.now;
        self.env.ids.key(prefix, now)
    }

    fn write(&mut self, key: &str, value: String) {
        self.writes.push((key.to_string(), value));
    }

    pub fn pane(&self, key: &str) -> Option<&Pane> {
        self.panes.iter().find(|p| p.key == key)
    }

    pub fn pane_mut(&mut self, key: &str) -> Option<&mut Pane> {
        self.panes.iter_mut().find(|p| p.key == key)
    }

    pub fn tab_of(&self, pane_key: &str) -> Option<usize> {
        self.tabs.iter().position(|t| leaves(&t.root).iter().any(|k| k == pane_key))
    }

    pub fn tab_index(&self, tab_key: &str) -> Option<usize> {
        self.tabs.iter().position(|t| t.key == tab_key)
    }

    pub fn active_tab(&self) -> Option<usize> {
        self.active_key.as_deref().and_then(|k| self.tab_of(k))
    }

    pub fn tab_project_of(&self, tab: &Tab) -> Option<String> {
        let pane_of = |k: &str| self.pane(k);
        tab.project.clone().or_else(|| self.pane(&primary_pane_key(&tab.root, &pane_of)).and_then(|p| p.cwd.clone()))
    }

    fn home_of(&self, ti: usize) -> String {
        self.tab_project_of(&self.tabs[ti]).unwrap_or_default()
    }

    fn unzoom(&mut self, ti: usize) {
        if let Some(t) = self.tabs.get_mut(ti) {
            t.zoom = None;
        }
    }

    fn settle(&mut self, ti: usize) {
        let home = self.home_of(ti);
        let res = {
            let project_of = |k: &str| self.pane(k).and_then(|p| p.project.clone()).unwrap_or_else(|| home.clone());
            settle_groups(&self.tabs[ti].root, &project_of, &same_project)
        };
        if res.root != self.tabs[ti].root {
            self.tabs[ti].root = res.root;
        }
        let groups = groups_of(&self.tabs[ti].root);
        match res.project {
            Some(p) => {
                if !p.is_empty() && !same_project(&p, &home) {
                    self.tabs[ti].project = Some(p);
                }
            }
            None => {
                if !groups.iter().any(|g| same_project(&g.project, &home)) {
                    if let Some(first) = groups.first().filter(|g| !g.project.is_empty()) {
                        self.tabs[ti].project = Some(first.project.clone());
                    }
                }
            }
        }
        let own = self.tabs[ti].project.clone().unwrap_or(home);
        let want = |project: Option<&str>| project.filter(|p| !p.is_empty() && !same_project(p, &own)).map(str::to_string);
        let parts: Vec<(Option<String>, Vec<String>)> =
            if groups.is_empty() { vec![(None, leaves(&self.tabs[ti].root))] } else { groups.into_iter().map(|g| (Some(g.project), g.keys)).collect() };
        for (project, keys) in parts {
            let v = want(project.as_deref());
            for k in keys {
                if let Some(p) = self.pane_mut(&k) {
                    if p.project != v {
                        p.project = v.clone();
                    }
                }
            }
        }
        let tab = &mut self.tabs[ti];
        if tab.zoom.as_ref().is_some_and(|z| !leaves(&tab.root).contains(z)) {
            tab.zoom = None;
        }
    }

    pub fn activate(&mut self, key: &str) {
        let Some(ti) = self.tab_of(key) else { return };
        if self.tabs[ti].zoom.as_deref() != Some(key) {
            self.unzoom(ti);
        }
        let folded = group_nodes(&self.tabs[ti].root).into_iter().find(|g| g.meta.folded == Some(true) && leaves(&g.node).iter().any(|k| k == key)).map(|g| g.group.clone());
        if let Some(project) = folded {
            let patch = GroupMetaPatch { folded: Some(Some(false)), ..GroupMetaPatch::default() };
            self.tabs[ti].root = set_group_meta(&self.tabs[ti].root, &project, &patch, &|a, b| a == b);
        }
        self.tabs[ti].focus = key.to_string();
        self.active_key = Some(key.to_string());
        let now = self.env.now;
        if let Some(p) = self.pane_mut(key) {
            p.focused_at = Some(now);
            p.attention = None;
        }
    }

    pub fn update(&mut self, key: &str, patch: &Map<String, Value>) {
        let Some(i) = self.panes.iter().position(|p| p.key == key) else { return };
        let Ok(Value::Object(mut obj)) = serde_json::to_value(&self.panes[i]) else { return };
        for (k, v) in patch {
            if v.is_null() {
                obj.remove(k);
            } else {
                obj.insert(k.clone(), v.clone());
            }
        }
        if let Ok(p) = serde_json::from_value::<Pane>(Value::Object(obj)) {
            self.panes[i] = p;
        }
    }

    pub fn wake(&mut self, keys: &[String]) {
        for k in keys {
            if let Some(p) = self.pane_mut(k) {
                if p.state == super::model::PaneState::Parked {
                    p.state = super::model::PaneState::Starting;
                }
            }
        }
    }

    pub fn remove(&mut self, key: &str) {
        let Some(i) = self.panes.iter().position(|p| p.key == key) else { return };
        self.panes.remove(i);
        self.drop_deferred(key);
        let Some(t) = self.tab_of_root(key) else { return };
        self.unzoom(t);
        match super::layout::remove_leaf(&self.tabs[t].root, key) {
            Some(root) => {
                self.tabs[t].root = root;
                self.settle(t);
                if self.tabs[t].focus == key {
                    self.tabs[t].focus = leaves(&self.tabs[t].root).first().cloned().unwrap_or_default();
                }
                if self.active_key.as_deref() == Some(key) {
                    self.active_key = Some(self.tabs[t].focus.clone());
                }
            }
            None => {
                self.tabs.remove(t);
                if self.active_key.as_deref() == Some(key) {
                    let n = self.tabs.len();
                    self.active_key = if n == 0 { None } else { Some(self.tabs[t.min(n - 1)].focus.clone()) };
                }
            }
        }
    }

    fn tab_of_root(&self, key: &str) -> Option<usize> {
        self.tab_of(key)
    }

    pub fn close_tab(&mut self, tab_key: &str) {
        let Some(ti) = self.tab_index(tab_key) else { return };
        for k in leaves(&self.tabs[ti].root) {
            self.remove(&k);
        }
    }

    pub fn remember(&mut self, dir: &str) {
        let key = crate::entities::dir_key(dir);
        let mut next = vec![dir.to_string()];
        next.extend(self.recent_dirs.iter().filter(|d| crate::entities::dir_key(d) != key).cloned());
        next.truncate(RECENT_LIMIT);
        self.recent_dirs = next;
        let text = serde_json::to_string(&self.recent_dirs).unwrap_or_default();
        self.write(super::persist::RECENT_KEY, text);
    }

    pub fn forget(&mut self, dir: &str) {
        let key = crate::entities::dir_key(dir);
        self.recent_dirs.retain(|d| crate::entities::dir_key(d) != key);
        let text = serde_json::to_string(&self.recent_dirs).unwrap_or_default();
        self.write(super::persist::RECENT_KEY, text);
    }

    pub fn session_live(&self, id: &str) -> bool {
        self.panes.iter().any(|p| self.holds_session(p, id)) || self.terminals.iter().any(|t| t.holds(id) && t.status != "stale" && t.ended_at.as_deref().is_none_or(str::is_empty))
    }

    fn holds_session(&self, p: &Pane, id: &str) -> bool {
        use super::model::PaneState::{Running, Starting};
        if !p.is_term() || !matches!(p.state, Running | Starting) || !super::closed::agent_live(p) {
            return false;
        }
        if p.agent_session_id.as_deref() == Some(id) {
            return true;
        }
        p.terminal_id.as_deref().and_then(|t| self.terminals.iter().find(|x| x.id == t)).is_some_and(|t| t.holds(id))
    }

    fn changed(&self) -> bool {
        self.baseline.0 != self.panes || self.baseline.1 != self.tabs || self.baseline.2 != self.active_key
    }

    fn mark_clean(&mut self) {
        self.baseline = (self.panes.clone(), self.tabs.clone(), self.active_key.clone());
    }

    fn last_focused(&self, keys: &[String]) -> Option<String> {
        let mut list: Vec<&String> = keys.iter().collect();
        list.sort_by(|a, b| {
            let fa = self.pane(a).and_then(|p| p.focused_at).unwrap_or(0.0);
            let fb = self.pane(b).and_then(|p| p.focused_at).unwrap_or(0.0);
            fb.partial_cmp(&fa).unwrap_or(std::cmp::Ordering::Equal)
        });
        list.first().map(|s| s.to_string())
    }
}

pub fn project_key(cwd: Option<&str>) -> String {
    cwd.unwrap_or("").to_string()
}

pub fn root_keys(n: &LayoutNode) -> Vec<String> {
    leaves(n)
}
