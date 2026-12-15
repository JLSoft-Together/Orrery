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
    Shell,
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
    next: u64,
}

pub const MAX_GROUPS: usize = 4;

impl Layout {
    fn new_id(&mut self) -> TabId {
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

    fn push_tab(&mut self, kind: TabKind) -> TabId {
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
        self.push_tab(TabKind::Shell)
    }

    pub fn split_right(&mut self, kind: TabKind, weight: f32) -> Option<TabId> {
        if self.groups.len() >= MAX_GROUPS {
            return None;
        }
        let id = self.new_id();
        let at = (self.focused + 1).min(self.groups.len());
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
            l.split_right(TabKind::Shell, 1.0);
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
}
