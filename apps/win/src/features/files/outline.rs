use super::edit_model::{grammar_of, outline_of};
use super::view::{FilesView, Viewer};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Timer, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Files;
use crate::ui::tokens::{Size, Space};
use core_vm::editor::outline::{OutlineItem, SymbolKind};
use gpui::{AnyElement, AppContext, Context, IntoElement, SharedString, UniformListScrollHandle, div, prelude::*, uniform_list};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

pub const DEBOUNCE_MS: u64 = 400;

pub(super) struct OutlineState {
    pub open: bool,
    pub items: Option<Rc<Vec<OutlineItem>>>,
    pub scroll: UniformListScrollHandle,
    token: u64,
    debounce: Timer,
}

impl OutlineState {
    pub fn new() -> OutlineState {
        OutlineState { open: false, items: None, scroll: UniformListScrollHandle::new(), token: 0, debounce: Timer::default() }
    }
}

pub fn kind_icon(k: SymbolKind) -> Icon {
    match k {
        SymbolKind::Class | SymbolKind::Type => Icon::FileCode,
        SymbolKind::Function | SymbolKind::Method => Icon::Tool,
        SymbolKind::Heading => Icon::FileText,
        SymbolKind::Key => Icon::Key,
        SymbolKind::Selector => Icon::Layout,
    }
}

impl FilesView {
    pub fn outline_open(&self) -> bool {
        self.outline.open
    }

    pub fn outline_items(&self) -> Option<&[OutlineItem]> {
        self.outline.items.as_ref().map(|i| i.as_slice())
    }

    pub fn outline_supported(&self) -> bool {
        self.open.as_deref().is_some_and(|p| grammar_of(p).is_some())
    }

    pub fn toggle_outline(&mut self, cx: &mut Context<Self>) {
        self.outline.open = !self.outline.open;
        if self.outline.open {
            self.refresh_outline(cx);
        }
        cx.notify();
    }

    pub(super) fn right_panels(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        out.extend(self.outline_panel(cx));
        out.extend(self.http_panel(cx));
        out
    }

    pub(super) fn schedule_outline(&mut self, cx: &mut Context<Self>) {
        self.schedule_http(cx);
        if !self.outline.open {
            return;
        }
        self.outline.debounce.set(cx, Duration::from_millis(DEBOUNCE_MS), |v: &mut FilesView, cx| v.refresh_outline(cx));
    }

    pub(super) fn refresh_outline(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone().filter(|_| self.outline.open && self.viewer == Viewer::Text) else { return };
        self.outline.token += 1;
        let mine = self.outline.token;
        let text = match self.edit.as_ref() {
            Some(e) => e.editor.read(cx).text(),
            None => self.lines.join("\n"),
        };
        let task = cx.background_spawn(async move { outline_of(&path, &text) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.outline.token == mine {
                    v.outline.items = found.map(Rc::new);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn outline_jump(&mut self, line: usize, cx: &mut Context<Self>) {
        let at = line.saturating_sub(1);
        match self.edit.as_ref() {
            Some(e) => e.editor.update(cx, |ed, cx| ed.seek(at, cx)),
            None => self.seek(at, cx),
        }
    }

    fn outline_row(&self, ix: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let item = self.outline.items.as_ref()?.get(ix)?.clone();
        let line = item.line;
        Some(
            kit::list_row(("files-ol", ix), false, cx)
                .h(Files::FIND_LINE_H)
                .debug_selector(move || format!("files-ol-{ix}"))
                .pl(kit::indent(item.depth.min(8) as u8))
                .child(kit::icon(kind_icon(item.kind), Tone::Tertiary, cx).size(Files::ROW_ICON))
                .child(kit::truncate(SharedString::from(item.name)).flex_1().min_w_0())
                .child(kit::caption(SharedString::from(line.to_string()), cx).flex_none())
                .on_click(cx.listener(move |this, _, _, cx| this.outline_jump(line, cx)))
                .into_any_element(),
        )
    }

    pub(super) fn outline_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.outline.open {
            return None;
        }
        let th = theme(cx);
        let body: AnyElement = match self.outline.items.as_ref().map(|i| i.len()) {
            None if !self.outline_supported() => kit::caption(t(cx, "files.outline.unsupported"), cx).p(Space::MD).into_any_element(),
            None => kit::shimmer(6, cx).into_any_element(),
            Some(0) => kit::caption(t(cx, "files.outline.empty"), cx).p(Space::MD).into_any_element(),
            Some(n) => uniform_list("files-outline", n, cx.processor(|this, r: Range<usize>, _, cx| r.filter_map(|ix| this.outline_row(ix, cx)).collect::<Vec<_>>()))
                .track_scroll(&self.outline.scroll)
                .size_full()
                .into_any_element(),
        };
        Some(
            div()
                .id("files-outline-panel")
                .debug_selector(|| "files-outline-panel".into())
                .w(Files::OUTLINE_W)
                .h_full()
                .flex_none()
                .flex()
                .flex_col()
                .border_l_1()
                .border_color(th.line)
                .bg(th.surface)
                .child(kit::strong(t(cx, "files.outline.title"), Tone::Primary, cx).h(Size::CONTROL).flex_none().px(Space::MD).flex().items_center())
                .child(div().flex_1().min_h_0().child(body))
                .into_any_element(),
        )
    }
}
