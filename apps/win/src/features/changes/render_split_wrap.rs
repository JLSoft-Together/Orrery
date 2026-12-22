use super::view::ChangesView;
use crate::ui::kit::{self, CodeScroll, Pair};
use crate::ui::theme::theme;
use core_vm::diff::{Side, SplitModel};
use gpui::{AnyElement, Context, Div, Window, canvas, div, prelude::*};
use std::sync::Arc;

#[derive(Default)]
pub struct SplitWrap {
    of: Arc<SplitModel>,
    pairs: Arc<Vec<Pair>>,
    pub(super) scroll: CodeScroll,
}

impl ChangesView {
    pub(super) fn sync_pairs(&mut self) {
        let split = &self.state.diff.split;
        if Arc::ptr_eq(&self.wrapped.of, split) {
            return;
        }
        self.wrapped.of = split.clone();
        self.wrapped.pairs = Arc::new(kit::split_pair_rows(split.left.len(), split.right.len(), &split.frags));
        self.wrapped.scroll.resync(self.wrapped.pairs.len());
    }

    pub fn split_pairs(&self) -> &[Pair] {
        &self.wrapped.pairs
    }

    pub(super) fn reveal_split(&mut self, side: Side, row: usize, cx: &mut Context<Self>) {
        if self.wrap(cx) {
            self.wrapped.scroll.reveal(kit::split_pair_of(&self.state.diff.split.frags, side, row));
        } else {
            self.split.reveal(side, row);
        }
    }

    fn wrap_cell(&mut self, side: Side, ix: Option<usize>, cx: &mut Context<Self>) -> Div {
        let cell = div().flex().flex_col().flex_1().min_w_0().overflow_hidden();
        let Some(ix) = ix else {
            let th = theme(cx);
            return cell.bg(crate::ui::theme::mix(th.surface, th.ink, kit::SPLIT_PAD_TINT));
        };
        let diff = self.state.diff.clone();
        let (rows, marks, prefix) = match side {
            Side::Left => (&diff.split.left, &diff.split_marks.0, "chg-wl"),
            Side::Right => (&diff.split.right, &diff.split_marks.1, "chg-wr"),
        };
        let row = self.split_cell(side, ix, true, rows, marks, prefix, cx);
        cell.child(row)
    }

    fn pair_row(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(&(l, r)) = self.wrapped.pairs.get(at) else { return div().into_any_element() };
        let frags = &self.state.diff.split.frags;
        let frag = l.and_then(|i| kit::split_frag_at(frags, Side::Left, i)).or_else(|| r.and_then(|i| kit::split_frag_at(frags, Side::Right, i))).copied();
        let th = theme(cx);
        let fill = frag.map_or_else(|| kit::split_gutter_base(th), |f| kit::split_connector_fill(f.kind, self.state.current == Some(f.block), th));
        let left = self.wrap_cell(Side::Left, l, cx).debug_selector(move || format!("chg-wrap-l-{at}"));
        let right = self.wrap_cell(Side::Right, r, cx).debug_selector(move || format!("chg-wrap-r-{at}"));
        div().w_full().flex().items_stretch().child(left).child(kit::split_gutter_space().bg(fill)).child(right).into_any_element()
    }

    pub(super) fn split_wrap_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.sync_pairs();
        let slots = [self.tsel.pane(Side::Left), self.tsel.pane(Side::Right)];
        let hook = canvas(|bounds, _, _| bounds, move |bounds, _, _, _| slots.iter().for_each(|s| s.set(bounds))).absolute().top_0().left_0().size_full();
        let mut scroll = std::mem::take(&mut self.wrapped.scroll);
        let list = kit::code_view("chg-split-wrap", 0, true, &mut scroll, cx, |this, ix, _: &mut Window, cx| this.pair_row(ix, cx));
        self.wrapped.scroll = scroll;
        let body = div().relative().flex_1().min_h_0().overflow_hidden().child(list).child(hook);
        div().size_full().flex().flex_col().child(Self::split_titles(cx)).child(body).into_any_element()
    }
}
