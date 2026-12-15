use super::super::layout::{groups_of, group_of, leaf, leaves, move_group, neighbor_group, set_group_meta, strict, take_group, Edge, FocusDir, GroupMetaPatch};
use super::super::model::Tab;
use super::place::AgentOpen;
use super::WorkspaceModel;

fn unique(keys: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in keys {
        if !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

impl WorkspaceModel {
    pub fn set_group_meta(&mut self, tab_key: &str, project: &str, patch: &GroupMetaPatch) -> bool {
        let Some(ti) = self.tab_index(tab_key) else { return false };
        let list = groups_of(&self.tabs[ti].root);
        let Some(own) = list.iter().find(|g| g.project == project).cloned() else { return false };
        let folding = patch.folded == Some(Some(true));
        if folding && !list.iter().any(|g| g.meta.folded != Some(true) && g.project != project) {
            return false;
        }
        self.tabs[ti].root = set_group_meta(&self.tabs[ti].root, project, patch, &strict);
        if folding {
            self.unzoom(ti);
            let shown: Vec<String> = groups_of(&self.tabs[ti].root).into_iter().filter(|g| g.meta.folded != Some(true)).flat_map(|g| g.keys).collect();
            let focus = self.tabs[ti].focus.clone();
            if own.keys.contains(&focus) || self.active_key.as_ref().is_some_and(|a| own.keys.contains(a)) {
                if let Some(next) = self.last_focused(&shown) {
                    if self.active_tab() == Some(ti) {
                        self.activate(&next);
                    } else {
                        self.tabs[ti].focus = next;
                    }
                }
            }
        }
        true
    }

    fn group_step(&self, dir: FocusDir) -> Option<(usize, String, String)> {
        let ti = self.active_tab()?;
        let key = self.active_key.as_deref()?;
        let from = group_of(&self.tabs[ti].root, key)?;
        let to = neighbor_group(&self.tabs[ti].root, &from, dir)?;
        Some((ti, from, to))
    }

    pub fn focus_group(&mut self, dir: FocusDir) -> bool {
        let Some((ti, _, to)) = self.group_step(dir) else { return false };
        let keys = groups_of(&self.tabs[ti].root).into_iter().find(|g| g.project == to).map(|g| g.keys).unwrap_or_default();
        match self.last_focused(&keys) {
            Some(next) => {
                self.activate(&next);
                true
            }
            None => false,
        }
    }

    pub fn shift_group(&mut self, dir: FocusDir) -> bool {
        let Some((ti, from, to)) = self.group_step(dir) else { return false };
        let edge = match dir {
            FocusDir::Left => Edge::Left,
            FocusDir::Right => Edge::Right,
            FocusDir::Up => Edge::Top,
            FocusDir::Down => Edge::Bottom,
        };
        let key = self.tabs[ti].key.clone();
        self.move_group(&key, &from, &to, edge);
        true
    }

    pub fn group_to_tab(&mut self, tab_key: &str, project: &str) -> Option<String> {
        let ti = self.tab_index(tab_key)?;
        let took = take_group(&self.tabs[ti].root, project, &strict)?;
        let rest = took.rest?;
        self.unzoom(ti);
        let keys = leaves(&took.node);
        self.tabs[ti].root = rest;
        if keys.contains(&self.tabs[ti].focus) {
            self.tabs[ti].focus = leaves(&self.tabs[ti].root).first().cloned().unwrap_or_default();
        }
        for k in &keys {
            if let Some(p) = self.pane_mut(k) {
                p.project = None;
            }
        }
        self.settle(ti);
        let focus = self.active_key.clone().filter(|a| keys.contains(a)).unwrap_or_else(|| keys.first().cloned().unwrap_or_default());
        let key = self.new_key('t');
        let made = Tab { key: key.clone(), root: took.node, focus: focus.clone(), project: Some(project.to_string()).filter(|p| !p.is_empty()), name: None, folded: None, zoom: None };
        let at = self.tab_index(tab_key).map_or(self.tabs.len(), |i| i + 1);
        self.tabs.insert(at, made);
        self.activate(&focus);
        Some(key)
    }

    pub fn move_group(&mut self, tab_key: &str, project: &str, near: &str, edge: Edge) {
        let Some(ti) = self.tab_index(tab_key) else { return };
        self.unzoom(ti);
        self.tabs[ti].root = move_group(&self.tabs[ti].root, project, near, edge, &strict);
        self.settle(ti);
    }

    pub fn group_keys(&self, tab_key: &str, project: &str) -> Vec<String> {
        self.tab_index(tab_key).and_then(|ti| groups_of(&self.tabs[ti].root).into_iter().find(|g| g.project == project)).map(|g| g.keys).unwrap_or_default()
    }

    pub fn group_panes(&mut self, keys: &[String]) -> Option<String> {
        let live: Vec<String> = unique(keys).into_iter().filter(|k| self.tab_of(k).is_some()).collect();
        let mut counts: Vec<(String, usize)> = Vec::new();
        for k in &live {
            let tk = self.tabs[self.tab_of(k)?].key.clone();
            match counts.iter_mut().find(|(t, _)| *t == tk) {
                Some(c) => c.1 += 1,
                None => counts.push((tk, 1)),
            }
        }
        if live.len() < 2 || counts.len() < 2 {
            return None;
        }
        let mut to = self.tabs[self.tab_of(&live[0])?].key.clone();
        let count_of = |t: &str, c: &[(String, usize)]| c.iter().find(|(k, _)| k == t).map_or(0, |x| x.1);
        for (t, n) in &counts {
            if *n > count_of(&to, &counts) {
                to = t.clone();
            }
        }
        for k in &live {
            let here = self.tab_of(k).map(|i| self.tabs[i].key.clone());
            if here.as_deref() != Some(&to) {
                self.move_pane_to_tab(k, &to);
            }
        }
        self.activate(&live[0]);
        Some(to)
    }

    pub fn ungroup_panes(&mut self, keys: &[String]) -> usize {
        let keep = self.active_key.clone();
        let mut n = 0;
        for k in unique(keys).into_iter().rev() {
            let Some(ti) = self.tab_of(&k) else { continue };
            if leaves(&self.tabs[ti].root).len() < 2 {
                continue;
            }
            self.detach_pane(&k);
            n += 1;
        }
        if let Some(k) = keep.filter(|k| self.tab_of(k).is_some()) {
            self.activate(&k);
        }
        n
    }

    pub fn bring_project(&mut self, tab_keys: &[String], dir: Option<&str>, target: &str, edge: Edge) -> Option<&'static str> {
        let to = self.tab_of(target)?;
        let to_key = self.tabs[to].key.clone();
        let own: Vec<String> = tab_keys.iter().filter(|k| **k != to_key && self.tab_index(k).is_some()).cloned().collect();
        if !own.is_empty() {
            for k in own.iter().rev() {
                self.merge_tab(k, target, edge);
            }
            return Some("merged");
        }
        let dir = dir.filter(|d| !d.is_empty())?;
        let kind = self.preset.clone();
        if !self.preset_enabled(&kind) || self.gate(&kind) {
            return None;
        }
        let pane = self.add_pane(&kind, Some(dir.to_string()), None, AgentOpen::default());
        self.remember(dir);
        let to = self.tab_index(&to_key)?;
        self.unzoom(to);
        self.attach(to, &leaf(&pane), dir, target, edge);
        self.tabs[to].focus = pane.clone();
        self.activate(&pane);
        Some("opened")
    }
}
