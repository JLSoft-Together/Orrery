use super::closing::After;
use super::layout::{LocalLaunch, TabId, TabKind, ToolTab, ViewMode};
use super::layout_ops::CLOSED_MAX;
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::vm::layouts::SavedLayout;
use gpui::{App, Context, Window};

pub const MRU_MAX: usize = 64;

impl WorkspaceView {
    pub(super) fn settle_quietly(&mut self, cx: &mut Context<Self>) {
        self.drop_closed();
        self.announce(cx);
    }

    pub(super) fn drop_closed(&mut self) {
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        self.terms.retain(|id, _| live.contains(id));
        self.tools.retain(|id, _| live.contains(id));
        self.layout.apply_weights(&self.saved_weights);
        self.touch_mru();
        self.hover.tab = None;
    }

    pub(super) fn announce(&mut self, cx: &mut Context<Self>) {
        cx.emit(WorkspaceEvent::Focused(self.active_session()));
        let fm = self.in_focus_mode();
        if fm != self.was_focus_mode {
            self.was_focus_mode = fm;
            cx.emit(WorkspaceEvent::FocusMode(fm));
        }
        self.poke_panes();
        cx.notify();
    }

    pub(super) fn touch_mru(&mut self) {
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        self.mru.retain(|id| live.contains(id));
        if let Some(id) = self.layout.active_tab().map(|t| t.id) {
            self.mru.retain(|x| *x != id);
            self.mru.insert(0, id);
        }
        for id in live {
            if !self.mru.contains(&id) {
                self.mru.push(id);
            }
        }
        self.mru.truncate(MRU_MAX);
    }

    pub fn mru(&self) -> &[TabId] {
        &self.mru
    }

    pub(super) fn remember(&mut self, id: TabId) {
        if let Some(c) = self.layout.closed_entry(id) {
            self.closed.push(c);
            let extra = self.closed.len().saturating_sub(CLOSED_MAX);
            self.closed.drain(..extra);
        }
    }

    pub fn close_tab(&mut self, id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        self.gate(After::Close(id), window, cx);
    }

    pub fn closed_count(&self) -> usize {
        self.closed.len()
    }

    pub fn reopen_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        while let Some(c) = self.closed.pop() {
            if let TabKind::Session(sid) = &c.kind
                && self.vm.read(cx).state_of(sid).is_none()
            {
                continue;
            }
            self.layout.place_back(&c);
            self.after_change(window, cx);
            return true;
        }
        false
    }

    pub fn in_focus_mode(&self) -> bool {
        self.focus_tab.is_some() && self.focus_tab == self.layout.active_tab().map(|t| t.id)
    }

    pub fn toggle_focus_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_tab = if self.in_focus_mode() { None } else { self.layout.active_tab().map(|t| t.id) };
        self.after_change(window, cx);
    }

    pub fn save_layout(&self, name: &str) -> SavedLayout {
        self.layout.to_saved(name)
    }

    pub fn restores(&self) -> u32 {
        self.restores
    }

    pub fn restore_layout(&mut self, saved: &SavedLayout, window: &mut Window, cx: &mut Context<Self>) {
        self.gate(After::Restore(Box::new(saved.clone())), window, cx);
    }

    fn tab_root(&self, kind: &TabKind, cx: &App) -> Option<String> {
        match kind {
            TabKind::Session(sid) => self.vm.read(cx).state_of(sid).and_then(|(_, s)| s.terminal(sid)).and_then(|t| t.cwd.clone()),
            TabKind::Local(l) => l.cwd.clone(),
            TabKind::Tool(ToolTab::Changes { repo }) => Some(repo.clone()),
            TabKind::Tool(ToolTab::Files { root }) => Some(root.clone()),
            TabKind::Tool(ToolTab::Log { repo }) => Some(repo.clone()),
        }
    }

    pub fn focus_project(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let root = std::path::Path::new(path);
        let hit = self.mru.iter().copied().find(|id| self.layout.tab(*id).and_then(|t| self.tab_root(&t.kind, cx)).is_some_and(|c| std::path::Path::new(&c).starts_with(root)));
        let Some(id) = hit else { return false };
        self.layout.activate(id);
        self.after_change(window, cx);
        true
    }

    pub fn new_shell_in(&mut self, cwd: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.launch(LocalLaunch::shell_in(Some(cwd.to_owned())));
        self.after_change(window, cx);
    }

    pub fn drop_session(&mut self, id: &str, group: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.drop_session(id, group);
        self.after_change(window, cx);
    }

    pub fn drop_session_edge(&mut self, id: &str, right: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.drop_session_edge(id, right);
        self.after_change(window, cx);
    }
}

impl WorkspaceView {
    pub fn move_tab(&mut self, id: TabId, group: usize, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.layout.move_tab(id, group, index) {
            self.after_change(window, cx);
        }
    }

    pub fn drop_to_edge(&mut self, id: TabId, right: bool, window: &mut Window, cx: &mut Context<Self>) {
        let at = if right { self.layout.groups.len() } else { 0 };
        if self.layout.drop_to_new_group(id, at) {
            self.after_change(window, cx);
        }
    }

    pub(super) fn set_mode(&mut self, id: TabId, mode: ViewMode, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.activate(id);
        self.layout.set_mode(id, mode);
        self.after_change(window, cx);
    }
}
