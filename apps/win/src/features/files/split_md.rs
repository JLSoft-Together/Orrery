use super::md_rows::md_doc;
use super::view::FilesView;
use crate::ui::kit::Timer;
use crate::ui::theme::theme;
use crate::vm::file_view::FileKind;
use core_vm::markdown::layout_local;
use gpui::{AnyElement, AppContext, Context, IntoElement, div, prelude::*};
use std::time::Duration;

pub const SPLIT_DEBOUNCE_MS: u64 = 300;

#[derive(Default)]
pub(super) struct SplitState {
    pub open: bool,
    pub token: u64,
    pub timer: Timer,
}

impl FilesView {
    pub fn split_supported(&self) -> bool {
        self.edit.is_some() && self.doc.kind == FileKind::Markdown
    }

    pub fn split_open(&self) -> bool {
        self.split.open && self.split_supported()
    }

    pub fn toggle_split(&mut self, cx: &mut Context<Self>) {
        self.split.open = !self.split.open;
        if self.split.open {
            self.refresh_split(cx);
        }
        cx.notify();
    }

    pub(super) fn schedule_split(&mut self, cx: &mut Context<Self>) {
        if !self.split_open() {
            return;
        }
        self.split.timer.set(cx, Duration::from_millis(SPLIT_DEBOUNCE_MS), |v: &mut FilesView, cx| v.refresh_split(cx));
    }

    pub(super) fn refresh_split(&mut self, cx: &mut Context<Self>) {
        if !self.split_open() {
            return;
        }
        let Some(text) = self.edit.as_ref().map(|e| e.editor.read(cx).text()) else { return };
        self.split.token += 1;
        let mine = self.split.token;
        let task = cx.background_spawn(async move { md_doc(layout_local(&text)) });
        cx.spawn(async move |this, cx| {
            let doc = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.split.token == mine && v.split_open() {
                    v.doc.swap_md(doc);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn split_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.split_open() || self.doc.md.is_none() {
            return None;
        }
        let line = theme(cx).line;
        let inner = self.md_panel(cx);
        Some(div().id("files-split-md").debug_selector(|| "files-split-md".into()).flex_1().min_w_0().h_full().border_l_1().border_color(line).child(inner).into_any_element())
    }
}
