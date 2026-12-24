use super::layout::{TabKind, ViewMode};
use super::view::WorkspaceView;
use crate::term::drop_paths::{DropAction, plan};
use gpui::{Context, Div, ExternalPaths, Stateful, Window, prelude::*};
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
