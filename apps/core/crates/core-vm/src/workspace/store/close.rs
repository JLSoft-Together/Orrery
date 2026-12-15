use std::collections::{BTreeMap, BTreeSet};

use super::super::clean::{same_project, sanitize_account};
use super::super::closed::{
    anchor_of, closed_pane, fallback_name, is_term_kind, wrap_group, ClosedAnchor, ClosedEntry, ClosedLoose, ClosedPane, ClosedTab, Side, CLOSED_MAX,
};
use super::super::layout::{dock_tree, group_of, leaf, leaves, map_leaves, remove_leaf, split, Edge, LayoutNode, SplitDir};
use super::super::model::{Pane, PaneState, Tab};
use super::action::Reopened;
use super::place::AgentOpen;
use super::WorkspaceModel;

impl WorkspaceModel {
    pub fn request_close(&mut self, keys: &[String], busy: &dyn Fn(&Pane) -> bool, record: bool) {
        let list: Vec<String> = keys.iter().filter(|k| self.pane(k).is_some()).cloned().collect();
        if list.iter().filter_map(|k| self.pane(k)).any(busy) {
            self.pending_close = Some(list);
            self.pending_quiet = !record;
            return;
        }
        if record {
            self.record_closed(&list);
        }
        for k in &list {
            self.remove(k);
        }
    }

    pub fn confirm_close(&mut self) {
        let keys = self.pending_close.take().unwrap_or_default();
        if !self.pending_quiet {
            self.record_closed(&keys);
        }
        self.pending_quiet = false;
        for k in &keys {
            self.remove(k);
        }
    }

    pub fn cancel_close(&mut self) {
        self.pending_close = None;
        self.pending_quiet = false;
    }

    fn name_for(&self, pane: &Pane) -> String {
        let named = self.closed_namer.as_ref().map(|f| f(pane)).filter(|n| !n.is_empty());
        named.unwrap_or_else(|| fallback_name(pane))
    }

    fn snap(&self, key: &str) -> Option<ClosedPane> {
        self.pane(key).map(|p| closed_pane(p, self.name_for(p)))
    }

    pub fn record_closed(&mut self, keys: &[String]) -> Option<ClosedEntry> {
        let gone: BTreeSet<&String> = keys.iter().filter(|k| self.pane(k).is_some()).collect();
        if gone.is_empty() {
            return None;
        }
        self.closed_seq += 1;
        let mut entry = ClosedEntry { id: self.closed_seq, at: self.env.now, tabs: Vec::new(), loose: Vec::new() };
        for (index, tab) in self.tabs.iter().enumerate() {
            let all = leaves(&tab.root);
            let mine: Vec<&String> = all.iter().filter(|k| gone.contains(k)).collect();
            if mine.is_empty() {
                continue;
            }
            if mine.len() == all.len() {
                let panes = all.iter().filter_map(|k| self.snap(k)).collect();
                entry.tabs.push(ClosedTab { root: map_leaves(&tab.root, &|k| k.to_string()), focus: tab.focus.clone(), name: tab.name.clone(), project: tab.project.clone(), index, panes });
                continue;
            }
            let mut root = Some(map_leaves(&tab.root, &|k| k.to_string()));
            for k in mine {
                let anchor = root.as_ref().and_then(|r| anchor_of(r, k));
                if let Some(pane) = self.snap(k) {
                    entry.loose.push(ClosedLoose { pane, anchor, project: tab.project.clone() });
                }
                root = root.and_then(|r| remove_leaf(&r, k));
            }
        }
        if entry.tabs.is_empty() && entry.loose.is_empty() {
            return None;
        }
        self.closed_stack.push(entry.clone());
        let n = self.closed_stack.len();
        if n > CLOSED_MAX {
            self.closed_stack.drain(..n - CLOSED_MAX);
        }
        Some(entry)
    }

    fn place_back(&mut self, pane_key: &str, anchor: &ClosedAnchor, map: &BTreeMap<String, String>) -> bool {
        let get = |k: &String| map.get(k).cloned().unwrap_or_else(|| k.clone());
        let group: Vec<String> = anchor.group.iter().map(get).collect();
        let sibling = get(&anchor.sibling_key);
        let Some(host) = self.tab_of(&sibling).or_else(|| group.iter().find_map(|k| self.tab_of(k))) else { return false };
        let item = leaf(pane_key);
        let want: BTreeSet<String> = group.iter().cloned().collect();
        let (dir, ratio, side) = (anchor.dir, anchor.ratio, anchor.side);
        let wrap = |n: &LayoutNode| if side == Side::A { split(dir, ratio, item.clone(), n.clone()) } else { split(dir, ratio, n.clone(), item.clone()) };
        match wrap_group(&self.tabs[host].root, &want, &wrap, false) {
            Some(root) => self.tabs[host].root = root,
            None => {
                let at = std::iter::once(&sibling).chain(group.iter()).find(|k| self.tab_of(k) == Some(host)).cloned().unwrap_or_default();
                let edge = match (dir, side) {
                    (SplitDir::Row, Side::A) => Edge::Left,
                    (SplitDir::Row, Side::B) => Edge::Right,
                    (SplitDir::Col, Side::A) => Edge::Top,
                    (SplitDir::Col, Side::B) => Edge::Bottom,
                };
                self.tabs[host].root = dock_tree(&self.tabs[host].root, &at, &item, edge);
            }
        }
        self.tabs[host].focus = pane_key.to_string();
        self.unzoom(host);
        true
    }

    fn make_closed(&mut self, c: &ClosedPane, map: &mut BTreeMap<String, String>, from: &mut Vec<String>) -> Option<String> {
        if let Some(r) = c.resume.as_deref().filter(|r| !r.is_empty()) {
            if self.panes.iter().any(|p| p.agent_session_id.as_deref() == Some(r) && matches!(p.state, PaneState::Running | PaneState::Starting)) {
                return None;
            }
        }
        let key = if is_term_kind(c.view.kind) {
            let account = sanitize_account(c.account.as_ref().map(|a| serde_json::Value::from(a.as_str())).as_ref());
            let extra = AgentOpen { account: Some(account), opened_by: c.opened_by.clone().filter(|o| !o.is_empty()), ..AgentOpen::default() };
            self.add_pane(&c.preset, c.cwd.clone(), c.resume.as_deref(), extra)
        } else {
            self.add_view(c.view.clone(), c.cwd.clone())
        };
        if let Some(p) = self.pane_mut(&key) {
            if let Some(pr) = c.project.clone().filter(|s| !s.is_empty()) {
                p.project = Some(pr);
            }
            if let Some(j) = c.job.clone().filter(|s| !s.is_empty()) {
                p.job = Some(j);
            }
        }
        map.insert(c.key.clone(), key.clone());
        from.push(c.key.clone());
        Some(key)
    }

    pub fn reopen_closed(&mut self) -> Option<Reopened> {
        let entry = self.closed_stack.pop()?;
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        let mut from: Vec<String> = Vec::new();
        let mut focus: Option<String> = None;
        for tab in &entry.tabs {
            for c in &tab.panes {
                self.make_closed(c, &mut map, &mut from);
            }
            let mut root = Some(tab.root.clone());
            for k in leaves(&tab.root) {
                if !map.contains_key(&k) {
                    root = root.and_then(|r| remove_leaf(&r, &k));
                }
            }
            let Some(root) = root else { continue };
            let mapped = map_leaves(&root, &|k| map.get(k).cloned().unwrap_or_else(|| k.to_string()));
            let first = map.get(&tab.focus).cloned().unwrap_or_else(|| leaves(&mapped).first().cloned().unwrap_or_default());
            let at = tab.index.min(self.tabs.len());
            let key = self.new_key('t');
            self.tabs.insert(at, Tab { key, root: mapped, focus: first.clone(), project: tab.project.clone(), name: tab.name.clone(), folded: None, zoom: None });
            self.settle(at);
            if focus.is_none() {
                focus = Some(first);
            }
        }
        for item in entry.loose.iter().rev() {
            let Some(key) = self.make_closed(&item.pane, &mut map, &mut from) else { continue };
            let placed = item.anchor.as_ref().is_some_and(|a| self.place_back(&key, a, &map));
            if !placed {
                let p = self.pane(&key);
                let project = p.and_then(|p| p.project.clone()).or_else(|| item.project.clone()).or_else(|| p.and_then(|p| p.cwd.clone()));
                self.push_tab(&key, project);
                if let Some(p) = self.pane_mut(&key) {
                    p.project = None;
                }
            } else if let Some(host) = self.tab_of(&key) {
                let want = self.pane(&key).and_then(|p| p.project.clone()).or_else(|| item.project.clone()).unwrap_or_default();
                let now = group_of(&self.tabs[host].root, &key);
                match now {
                    Some(g) if !same_project(&g, &want) => {
                        let near = leaves(&self.tabs[host].root).into_iter().find(|k| *k != key).unwrap_or_default();
                        if let Some(r) = remove_leaf(&self.tabs[host].root, &key) {
                            self.tabs[host].root = r;
                        }
                        self.attach(host, &leaf(&key), &want, &near, Edge::Right);
                    }
                    _ => {
                        let tab = self.tabs[host].clone();
                        let v = self.foreign_project(&tab, Some(&want).filter(|w| !w.is_empty()).map(String::as_str));
                        if let Some(p) = self.pane_mut(&key) {
                            p.project = v;
                        }
                        self.settle(host);
                    }
                }
            }
            focus = Some(key);
        }
        for p in self.panes.iter_mut() {
            if let Some(to) = p.opened_by.as_ref().and_then(|o| map.get(o)) {
                p.opened_by = Some(to.clone());
            }
        }
        if let Some(f) = focus {
            self.activate(&f);
        }
        let keys = from.iter().map(|k| map.get(k).cloned().unwrap_or_default()).collect();
        Some(Reopened { keys, from })
    }

    pub fn toggle_zoom(&mut self, key: &str) -> bool {
        let Some(ti) = self.tab_of(key) else { return false };
        if self.tabs[ti].zoom.as_deref() == Some(key) || leaves(&self.tabs[ti].root).len() < 2 {
            self.unzoom(ti);
            return false;
        }
        self.activate(key);
        self.tabs[ti].zoom = Some(key.to_string());
        true
    }

    pub fn clear_zoom(&mut self, tab_key: &str) {
        if let Some(ti) = self.tab_index(tab_key) {
            self.unzoom(ti);
        }
    }

    pub fn set_dirty(&mut self, key: &str, dirty: bool) {
        if let Some(p) = self.pane_mut(key) {
            if (p.dirty == Some(true)) != dirty {
                p.dirty = dirty.then_some(true);
            }
        }
    }
}
