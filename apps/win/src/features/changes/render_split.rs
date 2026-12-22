use super::model::Note;
use super::text_sel::items_of;
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, DiffItem, SplitPaint};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::tokens::{Size, Space};
use core_vm::diff::{DiffHighlight, DiffLayout, Side, SplitRow};
use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Div, Focusable, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, SharedString, Window, canvas, div, prelude::*,
    uniform_list,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

fn pane(list: impl IntoElement, slot: Rc<Cell<Bounds<Pixels>>>) -> Div {
    let hook = canvas(|bounds, _, _| bounds, move |bounds, _, _, _| slot.set(bounds)).absolute().top_0().left_0().size_full();
    div().relative().flex_1().min_w_0().h_full().overflow_hidden().child(list).child(hook)
}

impl ChangesView {
    pub(super) fn split_active(&self) -> bool {
        self.state.opts.layout == DiffLayout::Split && !self.state.diff.split.left.is_empty()
    }

    pub(super) fn split_rows(&mut self, side: Side, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let diff = self.state.diff.clone();
        let (rows, marks, prefix) = match side {
            Side::Left => (&diff.split.left, &diff.split_marks.0, "chg-sl"),
            Side::Right => (&diff.split.right, &diff.split_marks.1, "chg-sr"),
        };
        range.filter(|ix| *ix < rows.len()).map(|ix| self.split_cell(side, ix, false, rows, marks, prefix, cx)).collect()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn split_cell(
        &mut self,
        side: Side,
        ix: usize,
        wrap: bool,
        rows: &[SplitRow],
        marks: &[Vec<Range<usize>>],
        prefix: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let diff = self.state.diff.clone();
        let items = items_of(&diff, Some(side));
        let lang = self.state.selected.as_deref().and_then(Lang::detect);
        let tint = self.state.opts.highlight != DiffHighlight::None;
        let can_revert = self.state.can_revert_blocks();
        let Some(row) = rows.get(ix) else { return div().into_any_element() };
        let src = match side {
            Side::Left => &diff.split_src.0,
            Side::Right => &diff.split_src.1,
        }
        .get(ix)
        .copied()
        .flatten();
        let spans = match (lang, row) {
            (Some(l), SplitRow::Line { line, .. }) => tokenize(l, kit::trim_cr(&line.text), START).0,
            _ => Vec::new(),
        };
        let block = kit::split_row_block(row);
        let action = if can_revert {
            kit::split_revert_at(&diff.split.frags, side, ix).map(|b| {
                kit::revert_button(("chg-srv", b), t(cx, "diff.revert"), !self.state.busy, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.request_revert(b, cx)))
                    .into_any_element()
            })
        } else {
            None
        };
        let label = match row {
            SplitRow::Fold { count, .. } => Some(t_args(cx, "diff.fold", &[("count", count.to_string())])),
            _ => None,
        };
        let slice: &[Range<usize>] = marks.get(ix).map_or(&[], |m| m.as_slice());
        let text_sel = match (row, items.get(ix)) {
            (SplitRow::Line { line, .. }, Some(DiffItem::Row(_))) if self.tsel.side() == Some(side) => self.tsel.sel.and_then(|s| s.span(ix, kit::trim_cr(&line.text).len())),
            _ => None,
        };
        let paint = SplitPaint {
            side,
            spans: &spans,
            marks: slice,
            tint,
            current: block.is_some() && block == self.state.current,
            action,
            label,
            text_sel,
            wrap,
            selected: src.is_some_and(|s| self.state.is_side_selected(side, s)),
        };
        let el = kit::split_row((prefix, ix), row, paint, cx);
        let el = match row {
            SplitRow::Fold { key, .. } => {
                let key = key.clone();
                el.on_click(cx.listener(move |this, _, _, cx| this.expand_split_fold(&key, cx)))
            }
            SplitRow::Line { .. } => el
                .cursor_text()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| this.text_press(Some(side), ix, ev, window, cx)))
                .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, window, cx| this.text_drag(Some(side), ix, ev, window, cx)))
                .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.split_line_click(side, src, block, ev.modifiers().shift, window, cx))),
            _ => el.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.split_click(block, window, cx))),
        };
        if wrap { el.flex_grow(1.0).into_any_element() } else { el.into_any_element() }
    }

    pub fn split_line_click(&mut self, side: Side, src: Option<usize>, block: Option<usize>, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tsel.take_handled() || self.tsel.has_text() {
            return;
        }
        let Some(src) = src else { return self.split_click(block, window, cx) };
        if let Some(b) = block {
            self.state.focus_block(b);
        }
        self.state.select_side_row(side, src, extend);
        let h = self.comment_input.focus_handle(cx);
        window.focus(&h, cx);
        cx.notify();
    }

    pub fn split_click(&mut self, block: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.tsel.take_handled() || self.tsel.has_text() {
            return;
        }
        if let Some(b) = block {
            self.state.focus_block(b);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn split_scroll_top(&self, side: Side) -> f32 {
        self.split.top(side)
    }

    pub fn split_pane_bounds(&self, side: Side) -> Bounds<Pixels> {
        self.tsel.pane(side).get()
    }

    pub fn expand_split_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        self.tsel.reset();
        self.state.expand_split(key);
        let diff = self.state.diff.clone();
        self.split.set_counts(diff.split.left.len(), diff.split.right.len());
        self.sync_pairs();
        cx.notify();
    }

    pub(super) fn split_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.wrap(cx) {
            return self.split_wrap_view(cx);
        }
        let diff = self.state.diff.clone();
        self.split.set_counts(diff.split.left.len(), diff.split.right.len());
        self.split.sync(&diff.split.frags, self.state.opts.sync);
        let left = uniform_list("chg-split-l", diff.split.left.len(), cx.processor(|this, r: Range<usize>, _, cx| this.split_rows(Side::Left, r, cx)))
            .track_scroll(&self.split.left)
            .size_full();
        let right = uniform_list("chg-split-r", diff.split.right.len(), cx.processor(|this, r: Range<usize>, _, cx| this.split_rows(Side::Right, r, cx)))
            .track_scroll(&self.split.right)
            .size_full();
        let titles = Self::split_titles(cx);
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(pane(left, self.tsel.pane(Side::Left)))
            .child(kit::split_gutter(diff.split.clone(), &self.split, self.state.current, cx))
            .child(pane(right, self.tsel.pane(Side::Right)));
        div().size_full().flex().flex_col().child(titles).child(body).into_any_element()
    }

    pub(super) fn split_titles(cx: &mut Context<Self>) -> Div {
        let head = |key: &'static str, cx: &mut Context<Self>| div().flex_1().min_w_0().px(Space::MD).child(kit::caption(t(cx, key), cx));
        div().flex().flex_none().items_center().h(Size::GROUP_HEAD).child(head("diff.split.head", cx)).child(kit::split_gutter_space()).child(head("diff.split.work", cx))
    }

    pub(super) fn hint_text(&self, cx: &mut Context<Self>) -> Option<SharedString> {
        match self.state.note {
            Some(Note::Hint(k)) => Some(t(cx, k)),
            _ => None,
        }
    }
}
