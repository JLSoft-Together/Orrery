use super::layout::{Layout, LocalLaunch, TabId, TabKind};
use super::view::WorkspaceView;
use gpui::{Context, Window};

impl Layout {
    pub fn merge_sessions(&mut self, ids: &[String]) -> Option<TabId> {
        let mut list: Vec<&String> = Vec::new();
        for id in ids {
            if !list.contains(&id) {
                list.push(id);
            }
        }
        if list.len() < 2 {
            return None;
        }
        let anchor = list.iter().find(|s| self.find_session(s).is_some()).copied().unwrap_or(list[0]);
        let mut last = match self.find_session(anchor) {
            Some((g, i)) => self.groups[g].tabs[i].id,
            None => self.drop_session(anchor, self.focused),
        };
        for s in list {
            if s == anchor {
                continue;
            }
            let g = self.find_session(anchor).map_or(self.focused, |p| p.0);
            last = self.drop_session(s, g);
        }
        Some(last)
    }

    pub fn merge_onto(&mut self, from: &str, onto: &str) -> TabId {
        let g = match self.find_session(onto) {
            Some((g, _)) => g,
            None => {
                let opened = self.drop_session(onto, self.focused);
                self.position(opened).map_or(0, |p| p.0)
            }
        };
        self.drop_session(from, g)
    }

    pub fn detach_session(&mut self, session: &str) -> bool {
        let Some((g, i)) = self.find_session(session) else { return false };
        if self.groups[g].tabs.len() < 2 || self.groups.len() >= self.max {
            return false;
        }
        let id = self.groups[g].tabs[i].id;
        let at = self.groups.len();
        self.drop_to_new_group(id, at)
    }

    pub fn split_sessions(&mut self, ids: &[String]) -> usize {
        ids.iter().filter(|s| self.detach_session(s)).count()
    }

    pub fn split_beside(&mut self, session: &str, kind: TabKind) -> Option<TabId> {
        if self.groups.len() >= self.max {
            return None;
        }
        if let Some((g, i)) = self.find_session(session) {
            self.groups[g].active = i;
            self.focused = g;
        }
        self.split_right(kind, 1.0)
    }

    pub fn move_session(&mut self, session: &str, group: usize) -> bool {
        if group >= self.groups.len() || self.find_session(session).is_some_and(|p| p.0 == group) {
            return false;
        }
        self.drop_session(session, group);
        true
    }

    pub fn session_peers(&self, session: &str) -> Vec<String> {
        let Some((g, _)) = self.find_session(session) else { return Vec::new() };
        self.groups[g]
            .tabs
            .iter()
            .filter_map(|t| match &t.kind {
                TabKind::Session(s) if s != session => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    pub fn shape(&self) -> Vec<Vec<Option<String>>> {
        self.groups
            .iter()
            .map(|g| {
                g.tabs
                    .iter()
                    .map(|t| match &t.kind {
                        TabKind::Session(s) => Some(s.clone()),
                        _ => None,
                    })
                    .collect()
            })
            .collect()
    }
}

impl WorkspaceView {
    pub fn merge_sessions(&mut self, ids: &[String], window: &mut Window, cx: &mut Context<Self>) -> bool {
        let done = self.layout.merge_sessions(ids).is_some();
        if done {
            self.after_change(window, cx);
        }
        done
    }

    pub fn merge_onto(&mut self, from: &str, onto: &str, window: &mut Window, cx: &mut Context<Self>) {
        if from != onto {
            self.layout.merge_onto(from, onto);
            self.after_change(window, cx);
        }
    }

    pub fn split_sessions(&mut self, ids: &[String], window: &mut Window, cx: &mut Context<Self>) -> usize {
        let n = self.layout.split_sessions(ids);
        if n > 0 {
            self.after_change(window, cx);
        }
        n
    }

    pub fn detach_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let done = self.layout.detach_session(id);
        if done {
            self.after_change(window, cx);
        }
        done
    }

    pub fn move_session(&mut self, id: &str, group: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let done = self.layout.move_session(id, group);
        if done {
            self.after_change(window, cx);
        }
        done
    }

    pub fn split_beside(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let cwd = self.vm.read(cx).state_of(id).and_then(|(_, s)| s.terminal(id)).and_then(|t| t.cwd.clone());
        let done = self.layout.split_beside(id, TabKind::Local(LocalLaunch::shell_in(cwd))).is_some();
        if done {
            self.after_change(window, cx);
        }
        done
    }

    pub fn shape(&self) -> Vec<Vec<Option<String>>> {
        self.layout.shape()
    }

    pub fn session_peers(&self, id: &str) -> Vec<String> {
        self.layout.session_peers(id)
    }
}

#[cfg(test)]
mod tests {
    use super::super::layout::MAX_GROUPS;
    use super::*;

    fn ids(l: &Layout) -> Vec<TabId> {
        l.tab_ids().collect()
    }

    #[test]
    fn merge_pulls_sessions_into_one_group_and_keeps_tab_ids() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        l.split_right(TabKind::Session("c".into()), 1.0);
        let before = ids(&l);
        let last = l.merge_sessions(&["a".into(), "b".into(), "c".into()]).expect("merged");
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].tabs.len(), 3);
        let mut after = ids(&l);
        let mut sorted = before.clone();
        sorted.sort();
        after.sort();
        assert_eq!(after, sorted);
        assert!(l.groups[0].tabs.iter().any(|t| t.id == a));
        assert_eq!(l.active_tab().map(|t| t.id), Some(last));
        assert_eq!(l.focused, 0);
    }

    #[test]
    fn merge_opens_unopened_sessions_without_duplicates() {
        let mut l = Layout::default();
        l.open_session("a");
        let one = l.merge_sessions(&["a".into(), "z".into(), "z".into()]);
        assert!(one.is_some());
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].tabs.len(), 2);
        assert_eq!(l.merge_sessions(&["a".into(), "a".into()]), None);
        assert_eq!(l.merge_sessions(&["a".into()]), None);
        let mut empty = Layout::default();
        assert!(empty.merge_sessions(&["x".into(), "y".into()]).is_some());
        assert_eq!(empty.groups.len(), 1);
        assert_eq!(empty.groups[0].tabs.len(), 2);
    }

    #[test]
    fn merge_survives_groups_vanishing_while_tabs_move() {
        let mut l = Layout::default();
        l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        l.split_right(TabKind::Session("c".into()), 1.0);
        l.merge_sessions(&["c".into(), "b".into(), "a".into()]);
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].tabs.len(), 3);
        assert!(l.focused < l.groups.len());
    }

    #[test]
    fn merge_onto_opens_the_target_first_and_then_joins_it() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        let t = l.merge_onto("a", "b");
        assert_eq!(t, a);
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].tabs.len(), 2);
        let mut m = Layout::default();
        m.open_session("a");
        m.merge_onto("n", "z");
        assert_eq!(m.groups.len(), 1);
        assert_eq!(m.groups[0].tabs.len(), 3);
        assert_eq!(m.shape(), vec![vec![Some("a".to_owned()), Some("z".to_owned()), Some("n".to_owned())]]);
    }

    #[test]
    fn detach_and_split_keep_ids_and_respect_the_column_cap() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        let b = l.drop_session("b", 0);
        l.drop_session("c", 0);
        assert!(!l.detach_session("zz"));
        assert!(l.detach_session("b"));
        assert_eq!(l.groups.len(), 2);
        assert_eq!(l.position(b), Some((1, 0)));
        assert_eq!(l.position(a), Some((0, 0)));
        assert_eq!(l.focused, 1);
        assert!(!l.detach_session("b"));
        let n = l.split_sessions(&["a".into(), "c".into()]);
        assert_eq!(n, 1);
        assert_eq!(l.groups.len(), 3);
        let mut full = Layout::default();
        let all: Vec<String> = (0..=MAX_GROUPS).map(|i| format!("s{i}")).collect();
        for s in &all {
            full.drop_session(s, 0);
        }
        assert_eq!(full.split_sessions(&all), MAX_GROUPS - 1);
        assert_eq!(full.groups.len(), MAX_GROUPS);
        assert_eq!(full.split_sessions(&all), 0);
    }

    #[test]
    fn move_session_targets_a_group_and_ignores_its_own() {
        let mut l = Layout::default();
        l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        assert!(!l.move_session("a", 0));
        assert!(!l.move_session("a", 5));
        assert!(l.move_session("a", 1));
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].tabs.len(), 2);
        assert_eq!(l.session_peers("a"), vec!["b".to_owned()]);
        assert!(l.session_peers("none").is_empty());
    }

    #[test]
    fn split_beside_focuses_the_sessions_group_before_splitting() {
        let mut l = Layout::default();
        l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        l.focused = 1;
        let id = l.split_beside("a", TabKind::Local(LocalLaunch::shell_in(Some("/r".into())))).expect("split");
        assert_eq!(l.position(id), Some((1, 0)));
        assert_eq!(l.groups.len(), 3);
        assert_eq!(l.groups[2].tabs.len(), 1);
        let shape = l.shape();
        assert_eq!(shape[0], vec![Some("a".to_owned())]);
        assert_eq!(shape[1], vec![None]);
        assert_eq!(shape[2], vec![Some("b".to_owned())]);
        while l.split_right(TabKind::Local(LocalLaunch::shell()), 1.0).is_some() {}
        assert_eq!(l.groups.len(), MAX_GROUPS);
        l.focused = 3;
        l.groups[0].active = 0;
        assert!(l.split_beside("a", TabKind::Local(LocalLaunch::shell())).is_none());
        assert_eq!(l.focused, 3);
    }
}
