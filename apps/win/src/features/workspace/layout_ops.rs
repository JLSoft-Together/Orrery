use super::layout::{Group, Layout, LocalLaunch, Tab, TabId, TabKind, ToolTab, ViewMode};
use crate::vm::launch::LaunchAgent;
use crate::vm::layouts::{GROUPS_MAX, SavedGroup, SavedLayout, SavedTab, shifted};

pub const CLOSED_MAX: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct ClosedTab {
    pub kind: TabKind,
    pub mode: ViewMode,
    pub group: usize,
    pub index: usize,
}

pub fn reopen_kind(kind: &TabKind) -> TabKind {
    match kind {
        TabKind::Local(l) => TabKind::Local(LocalLaunch { name: l.name.clone(), ..LocalLaunch::shell_in(l.cwd.clone()) }),
        k => k.clone(),
    }
}

fn saved_tab(kind: &TabKind) -> Option<SavedTab> {
    Some(match kind {
        TabKind::Session(id) => SavedTab::Session { id: id.clone() },
        TabKind::Local(l) if l.review => return None,
        TabKind::Local(l) => SavedTab::Shell { cwd: l.cwd.clone(), name: l.name.clone() },
        TabKind::Tool(ToolTab::Changes { repo }) => SavedTab::Changes { repo: repo.clone() },
        TabKind::Tool(ToolTab::Files { root }) => SavedTab::Files { root: root.clone() },
        TabKind::Tool(ToolTab::Log { repo }) => SavedTab::Log { repo: repo.clone() },
    })
}

fn kind_of(t: &SavedTab) -> Option<TabKind> {
    Some(match t {
        SavedTab::Session { id } => TabKind::Session(id.clone()),
        SavedTab::Shell { cwd, name } => TabKind::Local(LocalLaunch { name: name.clone(), ..LocalLaunch::shell_in(cwd.clone()) }),
        SavedTab::Changes { repo } => TabKind::Tool(ToolTab::Changes { repo: repo.clone() }),
        SavedTab::Files { root } => TabKind::Tool(ToolTab::Files { root: root.clone() }),
        SavedTab::Log { repo } => TabKind::Tool(ToolTab::Log { repo: repo.clone() }),
        SavedTab::Unknown => return None,
    })
}

fn same(a: &TabKind, b: &TabKind) -> bool {
    match (a, b) {
        (TabKind::Local(x), TabKind::Local(y)) => !x.review && x.agent == LaunchAgent::Shell && y.agent == LaunchAgent::Shell && x.cwd == y.cwd,
        _ => a == b,
    }
}

impl Layout {
    pub fn drop_session(&mut self, session: &str, to_group: usize) -> TabId {
        if let Some((g, i)) = self.find_session(session) {
            let id = self.groups[g].tabs[i].id;
            if g != to_group && to_group < self.groups.len() {
                let end = self.groups[to_group].tabs.len();
                self.move_tab(id, to_group, end);
            }
            self.activate(id);
            return id;
        }
        if to_group < self.groups.len() {
            self.focused = to_group;
        }
        self.push_tab(TabKind::Session(session.to_owned()))
    }

    pub fn drop_session_edge(&mut self, session: &str, right: bool) -> TabId {
        let id = self.drop_session(session, self.focused);
        let at = if right { self.groups.len() } else { 0 };
        self.drop_to_new_group(id, at);
        id
    }

    pub fn launch_behind(&mut self, l: LocalLaunch) -> TabId {
        let kind = TabKind::Local(l);
        if self.groups.is_empty() {
            return self.push_tab(kind);
        }
        let id = self.new_id();
        let at = self.focused.min(self.groups.len() - 1);
        self.groups[at].tabs.push(Tab { id, kind, mode: ViewMode::Terminal });
        id
    }

    pub fn set_name(&mut self, id: TabId, name: Option<String>) -> bool {
        let tab = self.groups.iter_mut().flat_map(|g| &mut g.tabs).find(|t| t.id == id);
        let Some(Tab { kind: TabKind::Local(l), .. }) = tab else { return false };
        let changed = l.name != name;
        l.name = name;
        changed
    }

    pub fn position(&self, id: TabId) -> Option<(usize, usize)> {
        self.groups.iter().enumerate().find_map(|(g, grp)| grp.tabs.iter().position(|t| t.id == id).map(|i| (g, i)))
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.position(id).map(|(g, i)| &self.groups[g].tabs[i])
    }

    pub fn closed_entry(&self, id: TabId) -> Option<ClosedTab> {
        let (g, i) = self.position(id)?;
        let t = &self.groups[g].tabs[i];
        Some(ClosedTab { kind: t.kind.clone(), mode: t.mode, group: g, index: i })
    }

    pub fn place_back(&mut self, c: &ClosedTab) -> TabId {
        let kind = reopen_kind(&c.kind);
        if !matches!(kind, TabKind::Local(_))
            && let Some((g, i)) = self.groups.iter().enumerate().find_map(|(g, grp)| grp.tabs.iter().position(|t| t.kind == kind).map(|i| (g, i)))
        {
            self.groups[g].active = i;
            self.focused = g;
            return self.groups[g].tabs[i].id;
        }
        let id = self.new_id();
        let tab = Tab { id, kind, mode: c.mode };
        if let Some(grp) = self.groups.get_mut(c.group) {
            let at = c.index.min(grp.tabs.len());
            grp.tabs.insert(at, tab);
            grp.active = at;
            self.focused = c.group;
        } else if self.groups.len() < self.max {
            self.groups.push(Group::column(vec![tab], 1.0));
            self.focused = self.groups.len() - 1;
        } else {
            let g = self.focused.min(self.groups.len() - 1);
            self.groups[g].tabs.push(tab);
            self.groups[g].active = self.groups[g].tabs.len() - 1;
            self.focused = g;
        }
        id
    }

    pub fn to_saved(&self, name: &str) -> SavedLayout {
        let groups = self
            .groups
            .iter()
            .map(|g| {
                let all: Vec<Option<SavedTab>> = g.tabs.iter().map(|t| saved_tab(&t.kind)).collect();
                let kept: Vec<bool> = all.iter().map(Option::is_some).collect();
                SavedGroup { active: shifted(g.active, &kept), tabs: all.into_iter().flatten().collect(), weight: g.weight, below: g.below, height: g.height }
            })
            .collect();
        SavedLayout { name: name.to_owned(), groups, focused: self.focused }.sanitized()
    }

    pub fn restored(&self, saved: &SavedLayout, exists: &dyn Fn(&str) -> bool) -> Layout {
        let mut pool: Vec<Option<Tab>> = self.groups.iter().flat_map(|g| g.tabs.iter().cloned().map(Some)).collect();
        let mut out = Layout { groups: Vec::new(), focused: 0, max: self.max, next: self.next };
        let mut filled = Vec::new();
        for sg in saved.groups.iter().take(GROUPS_MAX) {
            let mut tabs = Vec::new();
            let mut kept = Vec::with_capacity(sg.tabs.len());
            for st in &sg.tabs {
                if let SavedTab::Session { id } = st
                    && !exists(id)
                {
                    kept.push(false);
                    continue;
                }
                let Some(kind) = kind_of(st) else {
                    kept.push(false);
                    continue;
                };
                kept.push(true);
                let reused = pool.iter_mut().find(|t| t.as_ref().is_some_and(|t| same(&t.kind, &kind))).and_then(Option::take);
                let tab = match reused {
                    Some(t) => t,
                    None => Tab { id: out.new_id(), kind, mode: ViewMode::Terminal },
                };
                tabs.push(tab);
            }
            filled.push(!tabs.is_empty());
            let active = shifted(sg.active, &kept);
            out.groups.push(Group { tabs, active, weight: sg.weight, below: sg.below && !out.groups.is_empty(), height: sg.height });
        }
        for g in (0..out.groups.len()).rev() {
            if out.groups[g].tabs.is_empty() {
                out.remove_group(g);
            }
        }
        let keep: Vec<Tab> = pool.into_iter().flatten().filter(|t| matches!(t.kind, TabKind::Local(_))).collect();
        if !keep.is_empty() {
            match out.groups.last_mut() {
                Some(g) => g.tabs.extend(keep),
                None => out.groups.push(Group::column(keep, 1.0)),
            }
        }
        out.focused = shifted(saved.focused, &filled);
        out
    }
}

impl Layout {
    pub fn open_tool_right(&mut self, tool: ToolTab) -> TabId {
        let kind = TabKind::Tool(tool);
        if self.groups.is_empty() {
            return self.push_tab(kind);
        }
        let len = self.groups.len();
        let next = self.column_of(self.focused).end;
        let target = if next < len {
            next
        } else if len < self.max {
            len
        } else {
            len - 1
        };
        let existing = self.groups.iter().flat_map(|g| g.tabs.iter()).find(|t| t.kind == kind).map(|t| t.id);
        if let Some(id) = existing {
            let moved = if target == len { self.drop_to_new_group(id, target) } else { self.move_tab(id, target, self.groups[target].tabs.len()) };
            if !moved {
                self.activate(id);
            }
            return id;
        }
        if target == len {
            if let Some(id) = self.split_right(kind.clone(), 1.0) {
                return id;
            }
            return self.push_tab(kind);
        }
        let id = self.new_id();
        let group = &mut self.groups[target];
        group.tabs.push(Tab { id, kind, mode: ViewMode::Terminal });
        group.active = group.tabs.len() - 1;
        self.focused = target;
        id
    }
}

impl Layout {
    pub fn focus_command(&mut self, command: &str) -> bool {
        let found = self.groups.iter().enumerate().find_map(|(g, grp)| grp.tabs.iter().position(|t| matches!(&t.kind, TabKind::Local(l) if l.command.as_deref() == Some(command))).map(|i| (g, i)));
        let Some((g, i)) = found else { return false };
        self.groups[g].active = i;
        self.focused = g;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_tabs_return_to_their_place() {
        let mut l = Layout::default();
        let a = l.open_session("a");
        let b = l.new_shell();
        l.split_right(TabKind::Session("c".into()), 1.0);
        let c = l.closed_entry(b).expect("entry");
        assert!(l.close(b));
        let back = l.place_back(&c);
        assert_eq!(l.position(back), Some((0, 1)));
        assert_ne!(back, b);
        let ca = l.closed_entry(a).expect("a");
        assert_eq!(l.place_back(&ca), a);
        let far = ClosedTab { group: 9, ..c };
        let id = l.place_back(&far);
        assert_eq!(l.position(id).map(|p| p.0), Some(2));
    }

    #[test]
    fn saved_layout_round_trip_keeps_running_shells() {
        let mut l = Layout::default();
        l.open_session("a");
        let shell = l.launch(LocalLaunch::shell_in(Some("/r".into())));
        l.open_tool(ToolTab::Files { root: "/r".into() });
        l.split_right(TabKind::Session("gone".into()), 1.0);
        let saved = l.to_saved("work");
        assert_eq!(saved.tab_count(), 4);
        let mut other = Layout::default();
        let keep = other.new_shell();
        other.next = l.next;
        other.groups[0].tabs.extend(l.groups[0].tabs.iter().filter(|t| t.id == shell).cloned());
        let back = other.restored(&saved, &|id| id != "gone");
        assert_eq!(back.groups.len(), 1);
        let ids: Vec<TabId> = back.groups[0].tabs.iter().map(|t| t.id).collect();
        assert!(ids.contains(&shell) && ids.contains(&keep));
        assert_eq!(back.groups[0].tabs.len(), 4);
        assert!(back.tab_ids().all(|id| back.position(id).is_some()));
    }

    #[test]
    fn log_tabs_dedupe_save_and_restore() {
        let mut l = Layout::default();
        let a = l.open_tool(ToolTab::Log { repo: "/r".into() });
        assert_eq!(l.open_tool(ToolTab::Log { repo: "/r".into() }), a);
        assert_ne!(l.open_tool(ToolTab::Changes { repo: "/r".into() }), a);
        let saved = l.to_saved("w");
        assert!(saved.groups[0].tabs.contains(&SavedTab::Log { repo: "/r".into() }));
        let back = Layout::default().restored(&saved, &|_| true);
        let kinds: Vec<&TabKind> = back.groups[0].tabs.iter().map(|t| &t.kind).collect();
        assert!(kinds.contains(&&TabKind::Tool(ToolTab::Log { repo: "/r".into() })));
        let mut with_unknown = saved.clone();
        with_unknown.groups[0].tabs.push(SavedTab::Unknown);
        assert_eq!(Layout::default().restored(&with_unknown, &|_| true).groups[0].tabs.len(), 2);
    }

    #[test]
    fn dropped_sessions_open_in_the_target_group_or_a_new_edge() {
        let mut l = Layout::default();
        let a = l.drop_session("a", 0);
        assert_eq!(l.position(a), Some((0, 0)));
        l.split_right(TabKind::Session("b".into()), 1.0);
        let c = l.drop_session("c", 1);
        assert_eq!(l.position(c), Some((1, 1)));
        assert_eq!(l.drop_session("a", 1), a);
        assert_eq!(l.position(a), Some((0, 2)));
        assert_eq!(l.groups.len(), 1);
        let d = l.drop_session_edge("d", false);
        assert_eq!(l.position(d), Some((0, 0)));
        assert_eq!(l.position(a), Some((1, 2)));
        assert_eq!(l.groups.len(), 2);
    }

    #[test]
    fn a_resumed_agent_tab_is_never_reopened_or_restored_as_a_new_agent() {
        let mut req = crate::vm::launch::LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
        req.resume = Some("0f8fad5b-d9cb-469f-a165-70867728950e".into());
        let kind = TabKind::Local(LocalLaunch::from_request(&req));
        match reopen_kind(&kind) {
            TabKind::Local(l) => assert_eq!((l.agent, l.cwd.as_deref(), l.command, l.resume), (LaunchAgent::Shell, Some("/r"), None, None)),
            other => panic!("{other:?}"),
        }
        match saved_tab(&kind) {
            Some(SavedTab::Shell { cwd, .. }) => assert_eq!(cwd.as_deref(), Some("/r")),
            other => panic!("{other:?}"),
        }
    }
}

#[cfg(test)]
mod right_tests {
    use super::super::layout::MAX_GROUPS;
    use super::*;

    fn files(root: &str) -> ToolTab {
        ToolTab::Files { root: root.to_owned() }
    }

    #[test]
    fn a_file_opens_in_a_new_right_group_when_there_is_none() {
        let mut l = Layout::default();
        l.open_session("s1");
        let id = l.open_tool_right(files("/r"));
        assert_eq!((l.groups.len(), l.focused), (2, 1));
        assert_eq!(l.groups[1].tabs[0].id, id);
    }

    #[test]
    fn an_existing_right_group_receives_the_tab() {
        let mut l = Layout::default();
        l.open_session("s1");
        l.split_right(TabKind::Session("s2".into()), 1.0);
        l.focused = 0;
        let id = l.open_tool_right(files("/r"));
        assert_eq!((l.groups.len(), l.focused, l.groups[1].tabs.len()), (2, 1, 2));
        assert_eq!(l.groups[1].tabs[1].id, id);
    }

    #[test]
    fn a_full_layout_reuses_the_last_group() {
        let mut l = Layout::default();
        l.open_session("s0");
        for i in 1..MAX_GROUPS {
            l.split_right(TabKind::Session(format!("s{i}")), 1.0);
        }
        assert_eq!((l.groups.len(), l.focused), (MAX_GROUPS, MAX_GROUPS - 1));
        l.open_tool_right(files("/r"));
        assert_eq!((l.groups.len(), l.groups[MAX_GROUPS - 1].tabs.len()), (MAX_GROUPS, 2));
    }

    #[test]
    fn the_same_file_tool_is_moved_not_duplicated() {
        let mut l = Layout::default();
        l.open_session("s1");
        l.new_shell();
        let id = l.open_tool(files("/r"));
        let again = l.open_tool_right(files("/r"));
        assert_eq!(again, id);
        assert_eq!(l.tab_ids().filter(|t| *t == id).count(), 1);
        assert_eq!((l.groups.len(), l.focused), (2, 1));
    }

    #[test]
    fn an_empty_layout_just_opens_the_tab() {
        let mut l = Layout::default();
        l.open_tool_right(files("/r"));
        assert_eq!(l.groups.len(), 1);
    }
}
