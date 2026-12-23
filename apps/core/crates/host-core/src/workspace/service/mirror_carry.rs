use std::collections::{BTreeMap, BTreeSet};

use core_vm::workspace::layout::{leaf, split_leaf, SplitDir};
use core_vm::workspace::{Pane, PaneState, Tab, WorkspaceModel};
use serde_json::Value;

use super::requests::PaneRequest;

#[derive(Default)]
pub struct Tracked {
    held: BTreeMap<String, u64>,
    closing: BTreeMap<String, u64>,
    aliases: BTreeMap<String, String>,
}

fn keep<T: Clone>(to: &mut Option<T>, from: &Option<T>) {
    if to.is_none() {
        to.clone_from(from);
    }
}

fn copy_live(old: &Pane, new: &mut Pane) {
    keep(&mut new.prefill, &old.prefill);
    keep(&mut new.prefill_submit, &old.prefill_submit);
    keep(&mut new.prefill_now, &old.prefill_now);
    keep(&mut new.type_keys, &old.type_keys);
    keep(&mut new.compact, &old.compact);
    keep(&mut new.opened_by, &old.opened_by);
    keep(&mut new.ran_command, &old.ran_command);
    if old.preset == new.preset {
        keep(&mut new.agent_session_id, &old.agent_session_id);
    }
    if let Some(v) = old.extra.get("prefillAuto") {
        new.extra.entry("prefillAuto").or_insert_with(|| v.clone());
    }
}

fn holds_leaf(node: &Value, key: &str) -> bool {
    node.get("pane").and_then(Value::as_str) == Some(key) || ["a", "b", "node"].iter().any(|k| node.get(*k).is_some_and(|n| holds_leaf(n, key)))
}

fn listed_tab(session: Option<&str>, key: &str) -> Option<String> {
    let doc: Value = serde_json::from_str(session?).ok()?;
    let tab = doc.get("tabs")?.as_array()?.iter().find(|t| t.get("root").is_some_and(|r| holds_leaf(r, key)))?;
    tab.get("key").and_then(Value::as_str).map(str::to_owned)
}

fn place(old: &WorkspaceModel, new: &mut WorkspaceModel, pane: &Pane, session: Option<&str>) {
    let was = old.tab_of(&pane.key).map(|i| &old.tabs[i]);
    let tab = listed_tab(session, &pane.key).or_else(|| was.map(|t| t.key.clone())).unwrap_or_else(|| format!("t{}", pane.key));
    match new.tab_index(&tab) {
        Some(i) => {
            let near = new.tabs[i].focus.clone();
            new.tabs[i].root = split_leaf(&new.tabs[i].root, &near, &pane.key, SplitDir::Row);
        }
        None => new.tabs.push(Tab { key: tab, root: leaf(&pane.key), focus: pane.key.clone(), project: was.and_then(|t| t.project.clone()), name: None, folded: None, zoom: None }),
    }
    new.panes.push(pane.clone());
    if new.active_key.is_none() {
        new.active_key = Some(pane.key.clone());
    }
}

fn rename(m: &mut WorkspaceModel, from: &str, to: &str) {
    for p in &mut m.panes {
        if p.key == from {
            p.key = to.to_owned();
        }
        if p.opened_by.as_deref() == Some(from) {
            p.opened_by = Some(to.to_owned());
        }
    }
}

fn listed_panes(doc: &Value) -> Vec<(String, Option<String>)> {
    let s = |p: &Value, k: &str| p.get(k).and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_owned);
    doc.get("panes").and_then(Value::as_array).map(|l| l.iter().filter_map(|p| Some((s(p, "key")?, s(p, "origin")))).collect()).unwrap_or_default()
}

impl Tracked {
    pub fn requested(&mut self, r: &PaneRequest, seq: u64) {
        match r {
            PaneRequest::Open(o) => {
                self.held.insert(o.key.clone(), seq);
            }
            PaneRequest::Wake { key } => {
                self.held.insert(key.clone(), seq);
            }
            PaneRequest::Close { key, confirm: false } => {
                self.held.remove(key);
                self.closing.insert(key.clone(), seq);
            }
            _ => {}
        }
    }

    pub fn actual<'k>(&'k self, key: &'k str) -> &'k str {
        self.aliases.get(key).map_or(key, String::as_str)
    }

    pub fn former(&self, key: &str) -> Vec<String> {
        self.aliases.iter().filter(|(from, to)| *to == key && *from != key).map(|(from, _)| from.clone()).collect()
    }

    pub fn adopt(&mut self, m: &mut WorkspaceModel, doc: &Value) {
        let taken = doc.get("seq").and_then(Value::as_u64);
        let done = |seq: u64| taken.is_none_or(|t| t >= seq);
        let panes = listed_panes(doc);
        let listed: BTreeSet<&str> = panes.iter().map(|(k, _)| k.as_str()).collect();
        for (key, origin) in &panes {
            let Some(origin) = origin.as_ref().filter(|o| *o != key) else { continue };
            let before = self.actual(origin).to_owned();
            if m.pane(key).is_none() && !listed.contains(before.as_str()) {
                rename(m, &before, key);
            }
            for v in self.aliases.values_mut().filter(|v| **v == before) {
                v.clone_from(key);
            }
            if before != *key {
                self.aliases.insert(before, key.clone());
            }
            self.aliases.insert(origin.clone(), key.clone());
            self.held.remove(origin);
            if let Some(seq) = self.closing.get(origin).copied() {
                self.closing.insert(key.clone(), seq);
            }
        }
        self.aliases.retain(|_, v| listed.contains(v.as_str()));
        self.held.retain(|k, seq| listed.contains(k.as_str()) || !done(*seq));
        self.closing.retain(|_, seq| !done(*seq));
    }

    pub fn carry(&self, old: &WorkspaceModel, new: &mut WorkspaceModel, session: Option<&str>) {
        new.closed_stack.clone_from(&old.closed_stack);
        for p in &old.panes {
            let held = self.held.contains_key(&p.key);
            if let Some(n) = new.pane_mut(&p.key) {
                copy_live(p, n);
                if held && n.state == PaneState::Parked && p.state != PaneState::Parked {
                    n.state = p.state;
                }
            } else if held {
                place(old, new, p, session);
            }
        }
        for key in self.closing.keys() {
            new.remove(key);
        }
    }
}
