use super::super::clean::{fits_group, is_agent_session_id, related, same_project, within};
use super::super::closed::ViewFields;
use super::super::layout::{
    dock_group, dock_spot, dock_tree, find_group, group_boxes, group_of, groups_of, leaf, leaves, split_leaf, strict, ungrouped, Edge, LayoutNode, Size,
    GROUP_CHROME_HEAD, GROUP_CHROME_PAD, MIN_PANE,
};
use super::super::model::{Pane, PaneState, Tab};
use super::open::{PaneSpec, Placement};
use super::WorkspaceModel;

#[derive(Clone, Debug, Default)]
pub(crate) struct AgentOpen {
    pub open_ticket: Option<String>,
    pub prefill: Option<String>,
    pub prefill_submit: bool,
    pub opened_by: Option<String>,
    pub account: Option<Option<String>>,
}

pub(crate) fn size_ok(s: Size) -> bool {
    s.w != 0.0 && s.h != 0.0 && !s.w.is_nan() && !s.h.is_nan()
}

impl WorkspaceModel {
    fn default_account(&self, preset: &str) -> Option<String> {
        if preset == "claude" || preset == "codex" {
            self.env.default_account.get(preset).cloned()
        } else {
            None
        }
    }

    pub(crate) fn add_pane(&mut self, preset: &str, cwd: Option<String>, resume: Option<&str>, extra: AgentOpen) -> String {
        let id = resume.filter(|r| preset != "shell" && is_agent_session_id(r)).map(str::to_string);
        let minted = (preset == "claude" && id.is_none() && extra.open_ticket.is_none()).then(|| self.env.ids.uuid());
        let account = match extra.account {
            Some(a) => a,
            None => self.default_account(preset),
        };
        let key = self.new_key('p');
        let pane = Pane {
            key: key.clone(),
            preset: preset.to_string(),
            cwd,
            resume: id.clone(),
            agent_session_id: id.or_else(|| minted.clone()),
            minted_session: minted,
            state: PaneState::Starting,
            open_ticket: extra.open_ticket,
            prefill: extra.prefill,
            prefill_submit: extra.prefill_submit.then_some(true),
            opened_by: extra.opened_by,
            account: account.filter(|a| !a.is_empty()),
            ..Pane::default()
        };
        self.panes.push(pane);
        key
    }

    pub(crate) fn add_view(&mut self, view: ViewFields, cwd: Option<String>) -> String {
        let key = self.new_key('p');
        self.panes.push(Pane { key: key.clone(), preset: "shell".into(), cwd, state: PaneState::Running, kind: view.kind, url: view.url, path: view.path, line: view.line, ..Pane::default() });
        key
    }

    pub(crate) fn add_spec(&mut self, spec: &PaneSpec, cwd: Option<String>) -> String {
        match spec {
            PaneSpec::Term { preset } => self.add_pane(preset, cwd, None, AgentOpen::default()),
            PaneSpec::View(view) => self.add_view(view.clone(), cwd),
        }
    }

    pub(crate) fn push_tab(&mut self, pane: &str, project: Option<String>) {
        let key = self.new_key('t');
        self.tabs.push(Tab { key, root: leaf(pane), focus: pane.to_string(), project, name: None, folded: None, zoom: None });
    }

    pub(crate) fn place_new(&mut self, pane: &str, split: Option<&Placement>) {
        let ti = split.and_then(|s| self.tab_of(&s.key));
        match (ti, split) {
            (Some(ti), Some(s)) => {
                self.tabs[ti].root = split_leaf(&self.tabs[ti].root, &s.key, pane, s.dir);
                self.settle(ti);
                self.tabs[ti].focus = pane.to_string();
                self.unzoom(ti);
            }
            _ => {
                let cwd = self.pane(pane).and_then(|p| p.cwd.clone());
                self.push_tab(pane, cwd);
            }
        }
        self.activate(pane);
    }

    pub(crate) fn project_tab(&self, cwd: Option<&str>) -> Option<usize> {
        let cwd = cwd.filter(|c| !c.is_empty());
        let matches = |t: &Tab| -> bool {
            let groups = groups_of(&t.root);
            if let (Some(c), false) = (cwd, groups.is_empty()) {
                return groups.iter().any(|g| !g.project.is_empty() && within(c, &g.project));
            }
            let project = self.tab_project_of(t).filter(|p| !p.is_empty());
            match cwd {
                Some(c) => project.is_some_and(|p| within(c, &p)),
                None => project.is_none(),
            }
        };
        if let Some(at) = self.active_tab().filter(|&i| matches(&self.tabs[i])) {
            return Some(at);
        }
        let last_focus = |t: &Tab| leaves(&t.root).iter().map(|k| self.pane(k).and_then(|p| p.focused_at).unwrap_or(0.0)).fold(0.0_f64, f64::max);
        let mut list: Vec<usize> = (0..self.tabs.len()).filter(|&i| matches(&self.tabs[i])).collect();
        list.sort_by(|&a, &b| last_focus(&self.tabs[b]).partial_cmp(&last_focus(&self.tabs[a])).unwrap_or(std::cmp::Ordering::Equal));
        list.first().copied()
    }

    pub(crate) fn join_project(&mut self, pane: &str, own_tab: bool) -> String {
        let cwd = self.pane(pane).and_then(|p| p.cwd.clone());
        let ti = if own_tab { None } else { self.project_tab(cwd.as_deref()) };
        let docked = match ti {
            Some(ti) => {
                let focus = self.tabs[ti].focus.clone();
                self.dock_near(ti, pane, Some(&focus), cwd.as_deref()).then_some(ti)
            }
            None => None,
        };
        match docked {
            Some(ti) => {
                self.tabs[ti].focus = pane.to_string();
                self.unzoom(ti);
            }
            None => self.push_tab(pane, cwd),
        }
        self.activate(pane);
        pane.to_string()
    }

    pub(crate) fn dock_near(&mut self, ti: usize, key: &str, prefer: Option<&str>, project: Option<&str>) -> bool {
        let size = self.env.canvas;
        let groups = groups_of(&self.tabs[ti].root);
        if groups.is_empty() {
            let home = self.home_of(ti);
            if let Some(p) = project.filter(|p| !p.is_empty()) {
                if home.is_empty() || !within(p, &home) {
                    return false;
                }
            }
            let focus = self.tabs[ti].focus.clone();
            let Some(spot) = dock_spot(&self.tabs[ti].root, Some(prefer.unwrap_or(&focus)), size, MIN_PANE) else { return false };
            self.tabs[ti].root = split_leaf(&self.tabs[ti].root, &spot.key, key, spot.dir);
            self.settle(ti);
            return true;
        }
        let focus = self.tabs[ti].focus.clone();
        let pick = match project {
            Some(p) => groups.iter().find(|g| fits_group(&g.project, Some(p))),
            None => groups
                .iter()
                .find(|g| prefer.is_some_and(|k| !k.is_empty() && g.keys.iter().any(|x| x == k)))
                .or_else(|| groups.iter().find(|g| g.keys.contains(&focus)))
                .or(groups.first()),
        };
        let Some(pick) = pick else { return false };
        let root = &self.tabs[ti].root;
        let Some(node) = find_group(root, &pick.project, &strict).map(|g| (*g.node).clone()) else { return false };
        let area = group_boxes(root).into_iter().find(|(k, _)| *k == pick.project).map(|(_, b)| b).unwrap_or(super::super::layout::UNIT);
        let room = Size { w: (size.w * area.w - 2.0 * GROUP_CHROME_PAD).max(0.0), h: (size.h * area.h - GROUP_CHROME_HEAD - GROUP_CHROME_PAD).max(0.0) };
        let want = prefer.filter(|k| pick.keys.iter().any(|x| x == k));
        let Some(spot) = dock_spot(&node, want, if size_ok(size) { room } else { size }, MIN_PANE) else { return false };
        self.tabs[ti].root = split_leaf(&self.tabs[ti].root, &spot.key, key, spot.dir);
        self.settle(ti);
        true
    }

    pub(crate) fn attach(&mut self, ti: usize, sub: &LayoutNode, project: &str, near: &str, edge: Edge) {
        let home = self.home_of(ti);
        let at = group_of(&self.tabs[ti].root, near).unwrap_or_else(|| home.clone());
        let flat = ungrouped(sub);
        let wanted = Some(project).filter(|p| !p.is_empty());
        if fits_group(&at, wanted) {
            let own = self.tabs[ti].project.clone().unwrap_or_else(|| home.clone());
            let v = (!at.is_empty() && !same_project(&at, &own)).then(|| at.clone());
            for k in leaves(&flat) {
                if let Some(p) = self.pane_mut(&k) {
                    p.project = v.clone();
                }
            }
            self.tabs[ti].root = dock_tree(&self.tabs[ti].root, near, &flat, edge);
        } else {
            let own = groups_of(&self.tabs[ti].root)
                .into_iter()
                .find(|g| fits_group(&g.project, wanted))
                .map(|g| g.project)
                .or_else(|| (!home.is_empty() && wanted.is_some_and(|p| within(p, &home))).then(|| home.clone()));
            let target = own.unwrap_or_else(|| project.to_string());
            self.tabs[ti].root = dock_group(&self.tabs[ti].root, &home, near, &target, &flat, edge, &same_project);
        }
        self.settle(ti);
    }

    pub(crate) fn foreign_project(&self, tab: &Tab, dir: Option<&str>) -> Option<String> {
        let dir = dir.filter(|d| !d.is_empty())?;
        if let Some(home) = self.tab_project_of(tab).filter(|h| !h.is_empty()) {
            if related(dir, &home) {
                return None;
            }
        }
        for k in leaves(&tab.root) {
            if let Some(own) = self.pane(&k).and_then(|p| p.project.clone()).filter(|o| !o.is_empty()) {
                if related(dir, &own) {
                    return Some(own);
                }
            }
        }
        Some(dir.to_string())
    }

    pub fn pane_project_of(&self, tab: Option<&Tab>, pane: &Pane) -> Option<String> {
        super::super::model::pane_project_of(tab, pane, &|k| self.pane(k))
    }
}
