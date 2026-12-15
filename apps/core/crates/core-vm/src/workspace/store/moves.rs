use std::collections::BTreeMap;

use serde_json::Value;

use super::super::clean::{clean_tab_name_str, parse_job};
use super::super::layout::{
    dock_spot, group_nodes, group_of, groups_of, leaf, leaves, move_group, move_pane, neighbor, remove_leaf, set_ratio, strict, swap_panes, Edge, FocusDir,
    LayoutNode, SplitDir, MIN_PANE,
};
use super::super::model::Tab;
use super::super::undo::LayoutSnapshot;
use super::WorkspaceModel;

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    v
}

impl WorkspaceModel {
    pub fn activate_tab(&mut self, tab_key: &str) {
        let Some(ti) = self.tab_index(tab_key) else { return };
        let focus = self.tabs[ti].focus.clone();
        self.active_key = Some(focus.clone());
        let now = self.env.now;
        if let Some(p) = self.pane_mut(&focus) {
            p.focused_at = Some(now);
        }
    }

    pub fn cycle_tab(&mut self, step: i64, scope: &[String]) {
        let keys: Vec<String> = if scope.is_empty() { self.tabs.iter().map(|t| t.key.clone()).collect() } else { scope.to_vec() };
        let n = keys.len() as i64;
        if n == 0 {
            return;
        }
        let current = self.active_tab().map(|i| self.tabs[i].key.clone()).unwrap_or_default();
        let at = keys.iter().position(|k| *k == current).map_or(-1, |i| i as i64);
        let i = if at < 0 {
            if step > 0 {
                0
            } else {
                n - 1
            }
        } else {
            ((at + step) % n + n) % n
        };
        let key = keys[i as usize].clone();
        self.activate_tab(&key);
    }

    pub fn move_focus(&mut self, dir: FocusDir) {
        let (Some(ti), Some(key)) = (self.active_tab(), self.active_key.clone()) else { return };
        if let Some(next) = neighbor(&self.tabs[ti].root, &key, dir) {
            self.activate(&next);
        }
    }

    pub(crate) fn unplace(&mut self, key: &str) -> bool {
        let Some(i) = self.tab_of(key) else { return false };
        self.unzoom(i);
        match remove_leaf(&self.tabs[i].root, key) {
            None => {
                self.tabs.remove(i);
            }
            Some(root) => {
                self.tabs[i].root = root;
                if self.tabs[i].focus == key {
                    self.tabs[i].focus = leaves(&self.tabs[i].root).first().cloned().unwrap_or_default();
                }
                self.settle(i);
            }
        }
        true
    }

    pub fn can_dock(&self, src: &str, target: &str) -> bool {
        src != target && self.tab_of(src).is_some() && self.tab_of(target).is_some()
    }

    pub fn move_pane(&mut self, src: &str, target: &str, edge: Edge) {
        let (Some(to), Some(from)) = (self.tab_of(target), self.tab_of(src)) else { return };
        if src == target || !self.can_dock(src, target) {
            return;
        }
        self.unzoom(from);
        self.unzoom(to);
        if from == to {
            let a = group_of(&self.tabs[to].root, src);
            let b = group_of(&self.tabs[to].root, target);
            if a == b {
                self.tabs[to].root = move_pane(&self.tabs[to].root, src, target, edge);
            } else if groups_of(&self.tabs[to].root).iter().find(|g| Some(&g.project) == a.as_ref()).is_some_and(|g| g.keys.len() == 1) {
                self.tabs[to].root = move_group(&self.tabs[to].root, a.as_deref().unwrap_or(""), b.as_deref().unwrap_or(""), edge, &strict);
            } else {
                if let Some(r) = remove_leaf(&self.tabs[to].root, src) {
                    self.tabs[to].root = r;
                }
                self.attach(to, &leaf(src), a.as_deref().unwrap_or(""), target, edge);
            }
            self.settle(to);
        } else {
            let tab = self.tabs[from].clone();
            let project = self.pane(src).map(|p| self.pane_project_of(Some(&tab), p).unwrap_or_default()).unwrap_or_default();
            let to_key = self.tabs[to].key.clone();
            self.unplace(src);
            if let Some(ti) = self.tab_index(&to_key) {
                self.attach(ti, &leaf(src), &project, target, edge);
            }
        }
        self.activate(src);
    }

    pub fn swap_panes(&mut self, a: &str, b: &str) {
        let Some(ti) = self.tab_of(a) else { return };
        if self.tab_of(b) != Some(ti) || group_of(&self.tabs[ti].root, a) != group_of(&self.tabs[ti].root, b) {
            return;
        }
        self.unzoom(ti);
        self.tabs[ti].root = swap_panes(&self.tabs[ti].root, a, b);
        self.activate(a);
    }

    pub fn swap_with(&mut self, dir: FocusDir) {
        let (Some(ti), Some(key)) = (self.active_tab(), self.active_key.clone()) else { return };
        if let Some(next) = neighbor(&self.tabs[ti].root, &key, dir) {
            self.swap_panes(&key, &next);
        }
    }

    pub fn merge_tab(&mut self, tab_key: &str, target: &str, edge: Edge) {
        let Some(i) = self.tab_index(tab_key) else { return };
        let Some(to) = self.tab_of(target) else { return };
        if i == to {
            return;
        }
        self.unzoom(to);
        let src = self.tabs[i].clone();
        let nodes = group_nodes(&src.root);
        let parts: Vec<(String, LayoutNode)> =
            if nodes.is_empty() { vec![(self.home_of(i), src.root.clone())] } else { nodes.into_iter().map(|g| (g.group.clone(), (*g.node).clone())).collect() };
        let to_key = self.tabs[to].key.clone();
        self.tabs.remove(i);
        let order: Vec<&(String, LayoutNode)> = if matches!(edge, Edge::Right | Edge::Bottom) { parts.iter().rev().collect() } else { parts.iter().collect() };
        for (project, node) in order {
            if let Some(ti) = self.tab_index(&to_key) {
                self.attach(ti, node, project, target, edge);
            }
        }
        self.activate(&src.focus);
    }

    pub fn detach_pane(&mut self, key: &str) {
        let Some(from) = self.tab_of(key) else { return };
        let Some(pane) = self.pane(key) else { return };
        if leaves(&self.tabs[from].root).len() < 2 {
            return;
        }
        let project = pane.project.clone().or_else(|| self.tabs[from].project.clone()).or_else(|| pane.cwd.clone());
        let from_key = self.tabs[from].key.clone();
        self.unplace(key);
        if let Some(p) = self.pane_mut(key) {
            p.project = None;
        }
        let at = self.tab_index(&from_key).map_or(self.tabs.len(), |i| i + 1);
        let tab_key = self.new_key('t');
        self.tabs.insert(at, Tab { key: tab_key, root: leaf(key), focus: key.to_string(), project, name: None, folded: None, zoom: None });
        self.activate(key);
    }

    pub fn set_job(&mut self, key: &str, raw: &str) -> Option<String> {
        let p = self.pane_mut(key)?;
        p.job = parse_job(Some(&Value::from(raw)));
        p.job.clone()
    }

    pub fn rename_tab(&mut self, tab_key: &str, name: &str) {
        if let Some(ti) = self.tab_index(tab_key) {
            self.tabs[ti].name = clean_tab_name_str(name);
        }
    }

    pub fn move_tab(&mut self, tab_key: &str, to: i64) {
        let Some(from) = self.tab_index(tab_key) else { return };
        let at = to.clamp(0, (self.tabs.len() as i64 - 1).max(0)) as usize;
        if at == from {
            return;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(at, tab);
    }

    pub fn set_folded(&mut self, tab_key: &str, folded: bool) {
        if let Some(ti) = self.tab_index(tab_key) {
            self.tabs[ti].folded = folded.then_some(true);
        }
    }

    pub fn ungroup(&mut self, tab_key: &str) {
        let Some(ti) = self.tab_index(tab_key) else { return };
        self.unzoom(ti);
        let keep = self.active_key.clone();
        for key in leaves(&self.tabs[ti].root).into_iter().skip(1).rev() {
            self.detach_pane(&key);
        }
        if let Some(k) = keep {
            self.activate(&k);
        }
    }

    pub fn move_pane_to_tab(&mut self, pane: &str, tab_key: &str) {
        let Some(ti) = self.tab_index(tab_key) else { return };
        if self.tab_of(pane) == Some(ti) {
            return;
        }
        let focus = self.tabs[ti].focus.clone();
        let spot = dock_spot(&self.tabs[ti].root, Some(&focus), self.env.canvas, MIN_PANE);
        let target = spot.as_ref().map_or(focus, |s| s.key.clone());
        let edge = if spot.is_some_and(|s| s.dir == SplitDir::Col) { Edge::Bottom } else { Edge::Right };
        self.move_pane(pane, &target, edge);
    }

    pub fn set_tab_ratio(&mut self, tab_key: &str, path: &str, ratio: f64) {
        if let Some(ti) = self.tab_index(tab_key) {
            self.tabs[ti].root = set_ratio(&self.tabs[ti].root, path, ratio);
        }
    }

    pub fn set_layout(&mut self, tab_key: &str, root: LayoutNode) -> bool {
        let Some(ti) = self.tab_index(tab_key) else { return false };
        if sorted(leaves(&root)) != sorted(leaves(&self.tabs[ti].root)) {
            return false;
        }
        self.unzoom(ti);
        self.tabs[ti].root = root;
        self.settle(ti);
        true
    }

    pub fn restore_layout(&mut self, snap: &LayoutSnapshot) -> bool {
        let now = sorted(self.tabs.iter().flat_map(|t| leaves(&t.root)).collect());
        let want = sorted(snap.tabs.iter().flat_map(|t| leaves(&t.root)).collect());
        if now.join("\n") != want.join("\n") {
            return false;
        }
        self.tabs = snap.tabs.clone();
        let projects: &BTreeMap<String, Option<String>> = &snap.projects;
        for p in self.panes.iter_mut() {
            if let Some(v) = projects.get(&p.key) {
                if p.project != *v {
                    p.project = v.clone();
                }
            }
        }
        let focus = snap.active.clone().filter(|a| self.tab_of(a).is_some()).or_else(|| self.tabs.first().map(|t| t.focus.clone()));
        if let Some(f) = focus {
            self.activate(&f);
        }
        true
    }
}
