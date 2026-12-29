use super::layout::{TabKind, ViewMode};
use super::view::WorkspaceView;
use crate::term::drop_paths::{DropAction, mention, plan};
use crate::ui::kit::DraggedPath;
use crate::vm::launch::LaunchAgent;
use gpui::{App, Context, Div, ExternalPaths, Stateful, Window, prelude::*};
use std::path::PathBuf;

impl WorkspaceView {
    fn group_has_terminal(&self, g: usize) -> bool {
        self.layout.groups.get(g).and_then(|grp| grp.active_tab()).is_some_and(|t| t.mode == ViewMode::Terminal && !matches!(t.kind, TabKind::Tool(_)))
    }

    pub(super) fn file_drop(&self, body: Stateful<Div>, g: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        if !self.group_has_terminal(g) {
            return body;
        }
        body.on_drop(cx.listener(move |this, paths: &ExternalPaths, window, cx| this.drop_files_on(paths.paths(), g, window, cx)))
            .on_drop(cx.listener(move |this, d: &DraggedPath, window, cx| this.drop_path_on(d, g, window, cx)))
    }

    fn agent_cwd(&self, pid: Option<u32>, cx: &App) -> Option<String> {
        match &self.layout.active_tab()?.kind {
            TabKind::Local(l) if l.agent == LaunchAgent::Shell => {
                let pid = pid?;
                self.vm.read(cx).state.terminals.iter().find(|t| t.ended_at.is_none() && t.pids().contains(&pid))?.cwd.clone()
            }
            kind => self.tab_cwd(kind, cx),
        }
    }

    fn drop_path_on(&mut self, d: &DraggedPath, g: usize, window: &mut Window, cx: &mut Context<Self>) {
        let term = self.layout.groups.get(g).and_then(|grp| grp.active_tab()).and_then(|t| self.terms.get(&t.id)).map(|(t, _)| t.clone());
        let Some(term) = term.filter(|t| t.read(cx).agent(cx).is_some()) else {
            return self.drop_files_on(&[PathBuf::from(&d.path)], g, window, cx);
        };
        self.layout.focused = g;
        self.focus_active(window, cx);
        cx.notify();
        let cwd = self.agent_cwd(term.read(cx).shell_pid(), cx);
        if let Some(text) = mention(&d.path, d.is_dir, cwd.as_deref()) {
            term.update(cx, |t, cx| t.paste_text(&text, cx));
        }
    }

    fn drop_files_on(&mut self, paths: &[PathBuf], g: usize, window: &mut Window, cx: &mut Context<Self>) {
        if g >= self.layout.groups.len() {
            return;
        }
        self.layout.focused = g;
        self.focus_active(window, cx);
        cx.notify();
        let DropAction::Paste(text) = plan(paths, true) else { return };
        if let Some(term) = self.active_terminal() {
            term.update(cx, |t, cx| t.paste_text(&text, cx));
        }
    }
}
