use std::collections::BTreeSet;

use core_vm::workspace::layout::{leaf, leaves, remove_leaf};
use core_vm::workspace::store::{WsIds, WsTerminal};
use core_vm::workspace::{Pane, PaneState, Tab};
pub use core_vm::workspace::{UiLayout, UiPane, WsPane};

use super::acts::Acts;
use super::model::ModelMirror;
use super::{summary, WorkspaceService};
use crate::config::uuid;
use crate::sync::lock;

pub struct HostIds;

impl WsIds for HostIds {
    fn key(&mut self, prefix: char, _now: f64) -> String {
        match prefix {
            'p' => uuid(),
            other => format!("{other}{}", uuid()),
        }
    }

    fn uuid(&mut self) -> String {
        uuid()
    }
}

#[derive(Default)]
pub struct UiSeen {
    keys: BTreeSet<String>,
    active: Option<String>,
}

fn full(v: &Option<String>) -> Option<String> {
    v.clone().filter(|s| !s.is_empty())
}

fn new_pane(p: &UiPane) -> Pane {
    let state = if p.started { PaneState::Starting } else { PaneState::Parked };
    let (resume, session) = (full(&p.resume), full(&p.session));
    Pane {
        cwd: full(&p.cwd),
        agent_session_id: resume.clone().or_else(|| session.clone()),
        minted_session: session.filter(|_| resume.is_none()),
        resume,
        ..Pane::new(&p.key, &p.preset, state)
    }
}

fn add(m: &mut ModelMirror, p: &UiPane) {
    let model = m.model_mut();
    let now = model.env.now;
    let key = model.env.ids.key('t', now);
    let pane = new_pane(p);
    let project = pane.cwd.clone();
    model.panes.push(pane);
    model.tabs.push(Tab { key, root: leaf(&p.key), focus: p.key.clone(), project, name: full(&p.name), folded: None, zoom: None });
}

fn own_tab(m: &mut ModelMirror, key: &str) {
    let model = m.model_mut();
    let Some(ti) = model.tabs.iter().position(|t| leaves(&t.root).iter().any(|k| k == key)) else { return };
    let Some(root) = remove_leaf(&model.tabs[ti].root, key) else { return };
    let now = model.env.now;
    let tab_key = model.env.ids.key('t', now);
    let project = model.pane(key).and_then(|p| p.cwd.clone());
    let host = &mut model.tabs[ti];
    host.zoom = None;
    if host.focus == key {
        host.focus = leaves(&root).first().cloned().unwrap_or_default();
    }
    host.root = root;
    model.tabs.push(Tab { key: tab_key, root: leaf(key), focus: key.to_owned(), project, name: None, folded: None, zoom: None });
}

fn listed(m: &ModelMirror) -> Vec<WsPane> {
    let model = m.model();
    let mut out = Vec::new();
    for tab in &model.tabs {
        for (i, p) in leaves(&tab.root).iter().filter_map(|k| model.pane(k)).filter(|p| p.is_term()).enumerate() {
            out.push(WsPane {
                key: p.key.clone(),
                preset: p.preset.clone(),
                cwd: p.cwd.clone(),
                resume: p.resume.clone(),
                session: p.minted_session.clone(),
                fork: p.fork == Some(true),
                name: full(&p.session_name),
                account: full(&p.account),
                launch: p.launch.clone(),
                parked: p.state == PaneState::Parked,
                tab: tab.key.clone(),
                tab_name: full(&tab.name).filter(|_| i == 0),
            });
        }
    }
    out
}

impl WorkspaceService {
    pub fn ui_attached(&self) -> bool {
        lock(&self.model).ui.is_some()
    }

    pub fn ui_panes(&self) -> Vec<WsPane> {
        listed(&lock(&self.model))
    }

    pub fn sync_ui(&self, ui: &UiLayout) -> Vec<WsPane> {
        let mut m = lock(&self.model);
        m.refresh(self.io.as_ref());
        let live: BTreeSet<String> = ui.panes.iter().map(|p| p.key.clone()).collect();
        let seen = m.ui.take();
        let first = seen.is_none();
        let seen = seen.unwrap_or_default();
        let known: Vec<String> = m.model().panes.iter().map(|p| p.key.clone()).collect();
        let gone: Vec<String> = known.iter().filter(|k| !live.contains(*k) && (first || seen.keys.contains(*k))).cloned().collect();
        if !first {
            m.model_mut().record_closed(&gone);
        }
        for k in &gone {
            m.model_mut().remove(k);
        }
        for k in known.iter().filter(|k| !live.contains(*k) && !gone.contains(*k)) {
            own_tab(&mut m, k);
        }
        for p in &ui.panes {
            if !known.contains(&p.key) {
                if !seen.keys.contains(&p.key) {
                    add(&mut m, p);
                }
                continue;
            }
            if let Some(x) = m.model_mut().pane_mut(&p.key).filter(|x| p.started && x.state == PaneState::Parked) {
                x.state = PaneState::Starting;
            }
        }
        if let Some(a) = ui.active.as_ref().filter(|a| seen.active.as_ref() != Some(*a) && m.model().active_key.as_ref() != Some(*a)) {
            m.model_mut().activate(a);
        }
        m.ui = Some(UiSeen { keys: live, active: ui.active.clone() });
        m.save_quiet(self.io.as_ref());
        let a = Acts::new(self.io.as_ref(), &mut m);
        summary::publish(&a, &mut lock(&self.summary));
        listed(&m)
    }
}

pub fn turned(t: &WsTerminal) -> bool {
    matches!(t.status.as_str(), "working" | "waiting")
}
