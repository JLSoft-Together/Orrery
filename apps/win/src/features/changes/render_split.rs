use super::model::Note;
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, SplitPaint};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::tokens::{Size, Space};
use core_vm::diff::{DiffHighlight, DiffLayout, Side, SplitRow};
use gpui::{AnyElement, ClickEvent, Context, Div, IntoElement, SharedString, Window, div, prelude::*, px, uniform_list};
use std::ops::Range;

fn pane(list: impl IntoElement) -> Div {
    div().flex_1().min_w_0().h_full().overflow_hidden().child(list)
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
        let lang = self.state.selected.as_deref().and_then(Lang::detect);
        let tint = self.state.opts.highlight != DiffHighlight::None;
        let can_revert = self.state.can_revert_blocks();
        let mut out = Vec::with_capacity(range.len());
        for ix in range {
            let Some(row) = rows.get(ix) else { continue };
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
            let paint = SplitPaint { side, spans: &spans, marks: slice, tint, current: block.is_some() && block == self.state.current, action, label };
            let el = kit::split_row((prefix, ix), row, paint, cx);
            let el = match row {
                SplitRow::Fold { key, .. } => {
                    let key = key.clone();
                    el.on_click(cx.listener(move |this, _, _, cx| this.expand_split_fold(&key, cx)))
                }
                _ => el.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.split_click(block, window, cx))),
            };
            out.push(el.into_any_element());
        }
        out
    }

    fn split_click(&mut self, block: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(b) = block {
            self.state.focus_block(b);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn expand_split_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        self.state.expand_split(key);
        let diff = self.state.diff.clone();
        self.split.set_counts(diff.split.left.len(), diff.split.right.len());
        cx.notify();
    }

    pub(super) fn split_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let diff = self.state.diff.clone();
        self.split.set_counts(diff.split.left.len(), diff.split.right.len());
        self.split.sync(&diff.split.frags, self.state.opts.sync);
        let left = uniform_list("chg-split-l", diff.split.left.len(), cx.processor(|this, r: Range<usize>, _, cx| this.split_rows(Side::Left, r, cx))).track_scroll(&self.split.left).size_full();
        let right = uniform_list("chg-split-r", diff.split.right.len(), cx.processor(|this, r: Range<usize>, _, cx| this.split_rows(Side::Right, r, cx))).track_scroll(&self.split.right).size_full();
        let head = |key: &'static str, cx: &mut Context<Self>| div().flex_1().min_w_0().px(Space::MD).child(kit::caption(t(cx, key), cx));
        let titles = div()
            .flex()
            .flex_none()
            .items_center()
            .h(Size::GROUP_HEAD)
            .child(head("diff.split.head", cx))
            .child(div().w(px(kit::SPLIT_GUTTER_W)).flex_none())
            .child(head("diff.split.work", cx));
        let body = div().flex_1().min_h_0().flex().child(pane(left)).child(kit::split_gutter(diff.split.clone(), &self.split, self.state.current, cx)).child(pane(right));
        div().size_full().flex().flex_col().child(titles).child(body).into_any_element()
    }

    pub(super) fn hint_text(&self, cx: &mut Context<Self>) -> Option<SharedString> {
        match self.state.note {
            Some(Note::Hint(k)) => Some(t(cx, k)),
            _ => None,
        }
    }
}
