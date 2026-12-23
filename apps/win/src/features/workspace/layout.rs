use crate::vm::launch::{LaunchAgent, LaunchRequest, REVIEW_COMMAND};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Terminal,
    Chat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabKind {
    Session(String),
    Local(LocalLaunch),
    Tool(ToolTab),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ToolTab {
    Changes { repo: String },
    Files { root: String },
    Log { repo: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalLaunch {
    pub agent: LaunchAgent,
    pub cwd: Option<String>,
    pub command: Option<String>,
    pub model: Option<String>,
    pub permission: Option<String>,
    pub effort: Option<String>,
    pub review: bool,
    pub resume: Option<String>,
    pub name: Option<String>,
}

impl LocalLaunch {
    pub fn shell() -> LocalLaunch {
        LocalLaunch { agent: LaunchAgent::Shell, cwd: None, command: None, model: None, permission: None, effort: None, review: false, resume: None, name: None }
    }

    pub fn shell_in(cwd: Option<String>) -> LocalLaunch {
        LocalLaunch { cwd, ..LocalLaunch::shell() }
    }

    pub fn from_request(r: &LaunchRequest) -> LocalLaunch {
        LocalLaunch { agent: r.agent, cwd: r.cwd(), command: r.command(), model: r.model_value(), permission: r.options.permission.clone(), effort: r.options.effort.clone().filter(|_| r.agent == LaunchAgent::Claude), review: false, resume: r.resume.clone(), name: None }
    }

    pub fn review(cwd: String) -> LocalLaunch {
        LocalLaunch { agent: LaunchAgent::Codex, cwd: Some(cwd), command: Some(REVIEW_COMMAND.to_owned()), model: None, permission: None, effort: None, review: true, resume: None, name: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: TabId,
    pub kind: TabKind,
    pub mode: ViewMode,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub weight: f32,
}

impl Group {
    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub groups: Vec<Group>,
    pub focused: usize,
    pub(super) next: u64,
}

pub const MAX_GROUPS: usize = 4;
pub const FIRST_GROUP_WEIGHT: f32 = 1.45;
pub const MIN_GROUP_FRAC: f32 = 0.12;

impl Layout {
    pub(super) fn new_id(&mut self) -> TabId {
        self.next += 1;
        TabId(self.next)
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.groups.get(self.focused)?.active_tab()
    }

    pub fn find_session(&self, session: &str) -> Option<(usize, usize)> {
        self.groups.iter().enumerate().find_map(|(g, grp)| grp.tabs.iter().position(|t| t.kind == TabKind::Session(session.to_owned())).map(|i| (g, i)))
    }

    pub fn tab_ids(&self) -> impl Iterator<Item = TabId> + '_ {
        self.groups.iter().flat_map(|g| g.tabs.iter().map(|t| t.id))
    }

    pub(super) fn push_tab(&mut self, kind: TabKind) -> TabId {
        let id = self.new_id();
        let tab = Tab { id, kind, mode: ViewMode::Terminal };
        if self.groups.is_empty() {
            self.groups.push(Group { tabs: vec![tab], active: 0, weight: 1.0 });
            self.focused = 0;
        } else {
            let g = &mut self.groups[self.focused];
            g.tabs.push(tab);
            g.active = g.tabs.len() - 1;
        }
        id
    }

    pub fn open_session(&mut self, session: &str) -> TabId {
        if let Some((g, i)) = self.find_session(session) {
            self.groups[g].active = i;
            self.focused = g;
            return self.groups[g].tabs[i].id;
        }
        self.push_tab(TabKind::Session(session.to_owned()))
    }

    pub fn new_shell(&mut self) -> TabId {
        self.push_tab(TabKind::Local(LocalLaunch::shell()))
    }

    pub fn launch(&mut self, l: LocalLaunch) -> TabId {
        self.push_tab(TabKind::Local(l))
    }

    pub fn open_tool(&mut self, tool: ToolTab) -> TabId {
        let kind = TabKind::Tool(tool);
        let found = self.groups.iter().enumerate().find_map(|(g, grp)| grp.tabs.iter().position(|t| t.kind == kind).map(|i| (g, i)));
        if let Some((g, i)) = found {
            self.groups[g].active = i;
            self.focused = g;
            return self.groups[g].tabs[i].id;
        }
        self.push_tab(kind)
    }

    pub fn drop_to_new_group(&mut self, id: TabId, at: usize) -> bool {
        let Some(from) = self.groups.iter().position(|g| g.tabs.iter().any(|t| t.id == id)) else { return false };
        if self.groups[from].tabs.len() == 1 || self.groups.len() >= MAX_GROUPS {
            return false;
        }
        let pos = self.groups[from].tabs.iter().position(|t| t.id == id).unwrap_or(0);
        let tab = self.groups[from].tabs.remove(pos);
        let src = &mut self.groups[from];
        src.active = src.active.min(src.tabs.len().saturating_sub(1));
        let at = at.min(self.groups.len());
        if self.groups.len() == 1 {
            self.groups[0].weight = FIRST_GROUP_WEIGHT;
        }
        self.groups.insert(at, Group { tabs: vec![tab], active: 0, weight: 1.0 });
        self.focused = at;
        true
    }

    pub fn weights(&self) -> Vec<f32> {
        self.groups.iter().map(|g| g.weight).collect()
    }

    pub fn apply_weights(&mut self, w: &[f32]) -> bool {
        if w.len() != self.groups.len() || w.len() < 2 || w.iter().any(|x| !x.is_finite() || *x <= 0.0) {
            return false;
        }
        for (g, x) in self.groups.iter_mut().zip(w) {
            g.weight = *x;
        }
        true
    }

    pub fn split_right(&mut self, kind: TabKind, weight: f32) -> Option<TabId> {
        if self.groups.len() >= MAX_GROUPS {
            return None;
        }
        let id = self.new_id();
        let at = (self.focused + 1).min(self.groups.len());
        if self.groups.len() == 1 {
            self.groups[0].weight = FIRST_GROUP_WEIGHT;
        }
        self.groups.insert(at, Group { tabs: vec![Tab { id, kind, mode: ViewMode::Terminal }], active: 0, weight });
        self.focused = at;
        Some(id)
    }

    pub fn activate(&mut self, id: TabId) -> bool {
        for (g, grp) in self.groups.iter_mut().enumerate() {
            if let Some(i) = grp.tabs.iter().position(|t| t.id == id) {
                grp.active = i;
                self.focused = g;
                return true;
            }
        }
        false
    }

    pub fn close(&mut self, id: TabId) -> bool {
        let Some(g) = self.groups.iter().position(|grp| grp.tabs.iter().any(|t| t.id == id)) else { return false };
        let grp = &mut self.groups[g];
        grp.tabs.retain(|t| t.id != id);
        grp.active = grp.active.min(grp.tabs.len().saturating_sub(1));
        if grp.tabs.is_empty() {
            self.groups.remove(g);
            self.focused = self.focused.min(self.groups.len().saturating_sub(1));
        }
        true
    }

    pub fn toggle_mode(&mut self) -> Option<ViewMode> {
        let g = self.groups.get_mut(self.focused)?;
        let tab = g.tabs.get_mut(g.active)?;
        tab.mode = match tab.mode {
            ViewMode::Terminal => ViewMode::Chat,
            ViewMode::Chat => ViewMode::Terminal,
        };
        Some(tab.mode)
    }

    pub fn set_mode(&mut self, id: TabId, mode: ViewMode) {
        for g in &mut self.groups {
            if let Some(t) = g.tabs.iter_mut().find(|t| t.id == id) {
                t.mode = mode;
            }
        }
    }

    pub fn move_tab(&mut self, id: TabId, to_group: usize, to_index: usize) -> bool {
        let Some(from) = self.groups.iter().position(|g| g.tabs.iter().any(|t| t.id == id)) else { return false };
        if to_group >= self.groups.len() {
            return false;
        }
        let pos = self.groups[from].tabs.iter().position(|t| t.id == id).unwrap_or(0);
        let mut at = to_index.min(self.groups[to_group].tabs.len());
        if from == to_group && (at == pos || at == pos + 1) {
            self.activate(id);
            return false;
        }
        let tab = self.groups[from].tabs.remove(pos);
        if from == to_group && at > pos {
            at -= 1;
        }
        self.groups[to_group].tabs.insert(at, tab);
        let src = &mut self.groups[from];
        src.active = src.active.min(src.tabs.len().saturating_sub(1));
        let mut target = to_group;
        if self.groups[from].tabs.is_empty() {
            self.groups.remove(from);
            if from < target {
                target -= 1;
            }
        }
        self.groups[target].active = at;
        self.focused = target;
        true
    }

    pub fn resize_seam(&mut self, seam: usize, frac: f32) -> bool {
        if seam + 1 >= self.groups.len() {
            return false;
        }
        let total: f32 = self.groups.iter().map(|g| g.weight).sum();
        let before: f32 = self.groups[..seam].iter().map(|g| g.weight).sum();
        let pair = self.groups[seam].weight + self.groups[seam + 1].weight;
        let min = MIN_GROUP_FRAC * total;
        if pair <= 2.0 * min {
            return false;
        }
        let left = (frac.clamp(0.0, 1.0) * total - before).clamp(min, pair - min);
        if (left - self.groups[seam].weight).abs() < f32::EPSILON {
            return false;
        }
        self.groups[seam].weight = left;
        self.groups[seam + 1].weight = pair - left;
        true
    }

    pub fn reset_seam(&mut self, seam: usize) {
        if seam + 1 < self.groups.len() {
            let half = (self.groups[seam].weight + self.groups[seam + 1].weight) / 2.0;
            self.groups[seam].weight = half;
            self.groups[seam + 1].weight = half;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_reuses_existing_session_tab() {
        let mut l = Layout::default();
        let a = l.open_session("s1");
        l.new_shell();
        assert_eq!(l.groups[0].tabs.len(), 2);
        assert_eq!(l.open_session("s1"), a);
        assert_eq!(l.groups[0].active, 0);
    }

    #[test]
    fn split_close_and_focus() {
        let mut l = Layout::default();
        l.open_session("s1");
        let b = l.split_right(TabKind::Session("s2".into()), 1.0).expect("split");
        assert_eq!(l.groups.len(), 2);
        assert_eq!(l.focused, 1);
        assert!(l.close(b));
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.focused, 0);
        for _ in 0..MAX_GROUPS {
            l.split_right(TabKind::Local(LocalLaunch::shell()), 1.0);
        }
        assert_eq!(l.groups.len(), MAX_GROUPS);
    }

    #[test]
    fn toggle_mode_flips_active_tab() {
        let mut l = Layout::default();
        assert_eq!(l.toggle_mode(), None);
        let id = l.open_session("s1");
        assert_eq!(l.toggle_mode(), Some(ViewMode::Chat));
        assert_eq!(l.active_tab().map(|t| t.mode), Some(ViewMode::Chat));
        l.set_mode(id, ViewMode::Terminal);
        assert_eq!(l.active_tab().map(|t| t.mode), Some(ViewMode::Terminal));
    }

    #[test]
    fn drag_reorders_and_moves_between_groups() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        let b = l.new_shell();
        let c = l.open_session("c");
        assert!(l.move_tab(c, 0, 0));
        assert_eq!(l.groups[0].tabs.iter().map(|t| t.id).collect::<Vec<_>>(), [c, a, b]);
        assert!(!l.move_tab(a, 0, 1));
        assert!(l.move_tab(a, 0, 3));
        assert_eq!(l.groups[0].tabs.iter().map(|t| t.id).collect::<Vec<_>>(), [c, b, a]);
        let d = l.split_right(TabKind::Session("d".into()), 1.0).expect("split");
        assert!(l.move_tab(b, 1, 0));
        assert_eq!(l.groups[1].tabs.iter().map(|t| t.id).collect::<Vec<_>>(), [b, d]);
        assert_eq!((l.focused, l.groups[1].active), (1, 0));
        assert!(l.move_tab(b, 0, 0));
        assert!(l.move_tab(d, 0, 9));
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.active_tab().map(|t| t.id), Some(d));
    }

    #[test]
    fn drop_at_edge_makes_a_group_and_tools_reuse_tabs() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        assert!(!l.drop_to_new_group(a, 1));
        let b = l.new_shell();
        assert!(l.drop_to_new_group(b, 1));
        assert_eq!(l.groups.len(), 2);
        assert_eq!((l.focused, l.groups[1].tabs[0].id), (1, b));
        assert_eq!(l.groups[0].weight, FIRST_GROUP_WEIGHT);
        let c = l.new_shell();
        assert!(l.drop_to_new_group(c, 0));
        assert_eq!(l.groups[0].tabs[0].id, c);
        assert_eq!(l.weights().len(), 3);
        assert!(l.apply_weights(&[1.0, 2.0, 3.0]));
        assert!(!l.apply_weights(&[1.0, 2.0]));
        assert_eq!(l.groups[2].weight, 3.0);
        let f = l.open_tool(ToolTab::Files { root: "/r".into() });
        l.open_session("a");
        assert_eq!(l.open_tool(ToolTab::Files { root: "/r".into() }), f);
        assert_ne!(l.open_tool(ToolTab::Changes { repo: "/r".into() }), f);
    }

    #[test]
    fn seam_resize_is_clamped_and_resets() {
        let mut l = Layout::default();
        l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        assert_eq!(l.groups[0].weight, FIRST_GROUP_WEIGHT);
        assert!(l.resize_seam(0, 0.5));
        let total: f32 = l.groups.iter().map(|g| g.weight).sum();
        assert!((l.groups[0].weight / total - 0.5).abs() < 1e-4);
        assert!(l.resize_seam(0, 0.0));
        assert!((l.groups[0].weight / total - MIN_GROUP_FRAC).abs() < 1e-4);
        assert!(!l.resize_seam(1, 0.5));
        l.reset_seam(0);
        assert_eq!(l.groups[0].weight, l.groups[1].weight);
    }
}
