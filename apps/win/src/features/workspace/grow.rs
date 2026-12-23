use super::layout::{Group, Layout, LocalLaunch, Tab, TabId, TabKind, ViewMode};
use super::view::WorkspaceView;
use gpui::{Context, Window};

impl Layout {
    pub fn add_group(&mut self, kind: TabKind, weight: f32) -> Option<TabId> {
        if self.groups.len() >= self.max {
            return None;
        }
        let id = self.new_id();
        self.insert_column(self.groups.len(), Group::column(vec![Tab { id, kind, mode: ViewMode::Terminal }], weight));
        Some(id)
    }
}

impl WorkspaceView {
    pub fn add_group(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let kind = match self.layout.active_tab().map(|t| t.kind.clone()) {
            Some(TabKind::Local(l)) => TabKind::Local(LocalLaunch::shell_in(l.cwd)),
            _ => TabKind::Local(LocalLaunch::shell_in(self.active_cwd(cx))),
        };
        let added = self.layout.add_group(kind, 1.0).is_some();
        if added {
            self.after_change(window, cx);
        }
        added
    }
}

#[cfg(test)]
mod tests {
    use super::super::layout::MAX_GROUPS;
    use super::*;

    #[test]
    fn add_group_appends_at_the_end_and_stops_at_the_max() {
        let mut l = Layout::default();
        l.open_session("a");
        l.split_right(TabKind::Session("b".into()), 1.0);
        l.focused = 0;
        let c = l.add_group(TabKind::Local(LocalLaunch::shell()), 1.0).expect("group");
        assert_eq!((l.groups.len(), l.focused, l.groups[2].tabs[0].id), (3, 2, c));
        while l.add_group(TabKind::Local(LocalLaunch::shell()), 1.0).is_some() {}
        assert_eq!(l.groups.len(), MAX_GROUPS);
    }
}
