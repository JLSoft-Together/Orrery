use super::layout::{Tab, TabId, TabKind};
use super::view::WorkspaceView;
use core_vm::worktree::flow::dir_key;
use gpui::{App, Context};
use std::collections::HashSet;

impl WorkspaceView {
    fn project_key(&self, cwd: &str, cx: &App) -> String {
        dir_key(self.vm.read(cx).worktrees.table.lookup(cwd).map_or(cwd, |e| e.main.as_str()))
    }

    fn tab_project(&self, tab: &Tab, cx: &App) -> Option<String> {
        let cwd = match &tab.kind {
            TabKind::Session(id) => self.vm.read(cx).state.terminal(id)?.cwd.clone(),
            kind => self.hosted_cwd(tab, cx).or_else(|| self.tab_root(kind, cx)),
        };
        Some(self.project_key(&cwd?, cx))
    }

    fn session_project(&self, id: &str, cx: &App) -> Option<String> {
        let cwd = self.vm.read(cx).state.terminal(id)?.cwd.clone()?;
        Some(self.project_key(&cwd, cx))
    }

    pub(super) fn mark_leaving(&mut self, id: TabId, cx: &App) {
        let Some(tab) = self.layout.tab(id) else { return };
        let mut ids: Vec<String> = tab.hosted.iter().cloned().collect();
        if let Some(project) = self.tab_project(tab, cx) {
            let ended = self.vm.read(cx).state.terminals.iter().filter(|t| t.ended_at.is_some());
            ids.extend(ended.filter(|t| self.session_project(&t.id, cx).as_ref() == Some(&project)).map(|t| t.id.clone()));
        }
        self.leaving.extend(ids);
    }

    pub(super) fn sweep_left_projects(&mut self, cx: &mut Context<Self>) {
        if self.leaving.is_empty() {
            return;
        }
        let gone: Vec<String> = {
            let state = &self.vm.read(cx).state;
            self.leaving.retain(|id| state.terminal(id).is_some());
            let open: HashSet<String> = self.layout.groups.iter().flat_map(|g| &g.tabs).filter_map(|t| self.tab_project(t, cx)).collect();
            let ended = self.leaving.iter().filter(|id| state.terminal(id).is_some_and(|t| t.ended_at.is_some()));
            ended.filter(|id| self.session_project(id, cx).is_none_or(|p| !open.contains(&p))).cloned().collect()
        };
        if gone.is_empty() {
            return;
        }
        self.leaving.retain(|id| !gone.contains(id));
        self.vm.update(cx, |m, cx| {
            for id in &gone {
                m.dismiss(id, cx);
            }
        });
    }
}
