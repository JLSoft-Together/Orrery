use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::Ordering;

pub use core_vm::workspace::PaneKind;
use core_vm::workspace::{Pane, PaneState, WorkspaceModel, WsAction};

use super::acts::Acts;
use super::WorkspaceService;
use crate::sync::lock;

pub const REQUESTS_MAX: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct OpenRequest {
    pub key: String,
    pub kind: PaneKind,
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
    pub ticket: Option<String>,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub tab: Option<String>,
    pub reveal: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaneRequest {
    Open(OpenRequest),
    Close { key: String, confirm: bool },
    Rename { key: String, name: String },
    Move { key: String, tab: String },
    Show { key: String, path: Option<String>, line: Option<u32>, focus: bool },
    Wake { key: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaneRequests {
    pub seq: u64,
    pub items: Vec<PaneRequest>,
}

#[derive(Default)]
pub struct RequestQueue {
    seq: u64,
    items: VecDeque<(u64, PaneRequest)>,
}

impl RequestQueue {
    pub fn push(&mut self, r: PaneRequest) -> u64 {
        if let Some((seq, _)) = self.items.back().filter(|(_, last)| *last == r) {
            return *seq;
        }
        if self.items.len() >= REQUESTS_MAX {
            self.items.pop_front();
        }
        self.seq += 1;
        self.items.push_back((self.seq, r));
        self.seq
    }

    pub fn take(&mut self) -> PaneRequests {
        PaneRequests { seq: self.seq, items: self.items.drain(..).map(|(_, r)| r).collect() }
    }
}

pub struct Shape {
    panes: BTreeMap<String, (Option<String>, PaneState)>,
    names: BTreeMap<String, Option<String>>,
}

fn tab_key(m: &WorkspaceModel, pane: &str) -> Option<String> {
    m.tab_of(pane).map(|i| m.tabs[i].key.clone())
}

pub fn line_of(line: Option<f64>) -> Option<u32> {
    line.filter(|l| *l >= 1.0 && *l <= f64::from(u32::MAX)).map(|l| l as u32)
}

pub fn target_path(p: &Pane) -> Option<String> {
    if p.kind == Some(PaneKind::Changes) { p.select.clone() } else { p.path.clone() }
}

impl Shape {
    pub fn of(m: &WorkspaceModel) -> Shape {
        Shape {
            panes: m.panes.iter().map(|p| (p.key.clone(), (tab_key(m, &p.key), p.state))).collect(),
            names: m.tabs.iter().map(|t| (t.key.clone(), t.name.clone())).collect(),
        }
    }

    fn open(&self, m: &WorkspaceModel, p: &Pane) -> PaneRequest {
        PaneRequest::Open(OpenRequest {
            key: p.key.clone(),
            kind: p.kind.unwrap_or(PaneKind::Term),
            preset: p.preset.clone(),
            cwd: p.cwd.clone().or_else(|| p.root.clone()),
            resume: p.resume.clone(),
            ticket: p.open_ticket.clone(),
            path: target_path(p),
            line: line_of(p.line),
            tab: tab_key(m, &p.key).filter(|t| self.names.contains_key(t)),
            reveal: false,
        })
    }

    pub fn diff(&self, m: &WorkspaceModel) -> Vec<PaneRequest> {
        let mut out: Vec<PaneRequest> = self.panes.keys().filter(|k| m.pane(k).is_none()).map(|k| PaneRequest::Close { key: k.clone(), confirm: false }).collect();
        for p in &m.panes {
            let Some((tab, state)) = self.panes.get(&p.key) else {
                out.push(self.open(m, p));
                continue;
            };
            if *state == PaneState::Parked && p.state != PaneState::Parked {
                out.push(PaneRequest::Wake { key: p.key.clone() });
            }
            let now = tab_key(m, &p.key);
            if let Some(to) = now.filter(|t| Some(t) != tab.as_ref() && self.names.contains_key(t)) {
                out.push(PaneRequest::Move { key: p.key.clone(), tab: to });
            }
        }
        for t in &m.tabs {
            if self.names.get(&t.key).is_some_and(|n| *n != t.name) {
                out.push(PaneRequest::Rename { key: t.focus.clone(), name: t.name.clone().unwrap_or_default() });
            }
        }
        out
    }
}

fn has_text(p: &Pane) -> bool {
    [&p.prefill, &p.type_keys].iter().any(|t| t.as_deref().is_some_and(|t| !t.is_empty()))
}

fn wake_waiting(a: &mut Acts) {
    let keys: Vec<String> = a.m.model().panes.iter().filter(|p| p.state == PaneState::Parked && has_text(p)).map(|p| p.key.clone()).collect();
    if !keys.is_empty() {
        a.m.dispatch(a.io, WsAction::Wake(keys));
    }
}

impl WorkspaceService {
    pub fn take_requests(&self) -> PaneRequests {
        self.takes.store(true, Ordering::SeqCst);
        lock(&self.requests).take()
    }

    pub fn actual_key(&self, key: &str) -> String {
        lock(&self.model).actual(key).to_owned()
    }

    pub(super) fn emit(&self, a: &mut Acts, before: &Shape) {
        wake_waiting(a);
        let mut list = before.diff(a.m.model());
        if let Some(keys) = a.m.model().pending_close.clone() {
            a.m.model_mut().cancel_close();
            list.extend(keys.into_iter().map(|key| PaneRequest::Close { key, confirm: true }));
        }
        for r in &mut list {
            if let PaneRequest::Open(o) = r {
                if a.at_focus.contains(&o.key) {
                    o.tab = None;
                }
            }
        }
        list.append(&mut a.shows);
        let reveals = std::mem::take(&mut a.reveals);
        for key in &reveals {
            let opened = list.iter_mut().find_map(|r| match r {
                PaneRequest::Open(o) if o.key == *key => Some(o),
                _ => None,
            });
            match opened {
                Some(o) => o.reveal = true,
                None => list.push(PaneRequest::Show { key: key.clone(), path: None, line: None, focus: true }),
            }
        }
        if list.is_empty() {
            return;
        }
        {
            let mut q = lock(&self.requests);
            for r in list {
                let seq = q.push(r.clone());
                a.m.requested(&r, seq);
            }
        }
        a.io.changed(a.m.rev());
        for key in &reveals {
            a.io.reveal(key);
        }
    }
}
