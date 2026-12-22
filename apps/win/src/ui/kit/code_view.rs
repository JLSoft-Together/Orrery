use super::editor_scrollbar::{SbState, ScrollSrc, bars};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::parts::CodeView;
use gpui::{
    AnyElement, Context, ListAlignment, ListHorizontalSizingBehavior, ListOffset, ListState, Pixels, ScrollStrategy, UniformListScrollHandle, Window, div, list, prelude::*, px,
    uniform_list,
};
use std::ops::Range;
use std::rc::Rc;

pub fn visible_rows(offset_y: f32, height: f32, row: f32, count: usize) -> Range<usize> {
    if count == 0 || row <= 0.0 {
        return 0..0;
    }
    let first = ((-offset_y).max(0.0) / row).floor() as usize;
    let n = ((height.max(0.0) / row).ceil() as usize).max(1);
    first.min(count)..(first + n).min(count)
}

pub struct CodeScroll {
    uniform: UniformListScrollHandle,
    list: ListState,
    count: usize,
    row: f32,
    sb: SbState,
}

impl Default for CodeScroll {
    fn default() -> Self {
        CodeScroll::with_row(f32::from(Size::CODE_ROW))
    }
}

impl CodeScroll {
    pub fn with_row(row: f32) -> Self {
        CodeScroll { uniform: UniformListScrollHandle::new(), list: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST), count: 0, row, sb: SbState::default() }
    }

    pub fn viewer() -> Self {
        CodeScroll::with_row(f32::from(CodeView::ROW))
    }

    pub fn src(&self, wrap: bool) -> ScrollSrc {
        if wrap { ScrollSrc::List(self.list.clone()) } else { ScrollSrc::Uniform { handle: self.uniform.clone(), row: self.row, count: self.count } }
    }

    pub fn row(&self) -> f32 {
        self.row
    }

    pub fn sync(&mut self, count: usize) {
        if self.count != count {
            self.count = count;
            self.list.reset(count);
        }
    }

    pub fn resync(&mut self, count: usize) {
        if self.count == count {
            self.list.remeasure();
            return;
        }
        let top = self.list.logical_scroll_top();
        self.sync(count);
        self.list.scroll_to(top);
    }

    pub fn visible(&self, wrap: bool) -> Range<usize> {
        let row = self.row;
        if wrap {
            let top = self.list.logical_scroll_top().item_ix;
            let h = f32::from(self.list.viewport_bounds().size.height);
            return visible_rows(-(top as f32) * row, h, row, self.count);
        }
        let st = self.uniform.0.borrow();
        let (off, bounds) = (st.base_handle.offset(), st.base_handle.bounds());
        visible_rows(f32::from(off.y), f32::from(bounds.size.height), row, self.count)
    }

    pub fn offset_x(&self) -> Pixels {
        self.uniform.0.borrow().base_handle.offset().x
    }

    pub fn reveal(&self, ix: usize) {
        if ix < self.count {
            self.uniform.scroll_to_item(ix, ScrollStrategy::Nearest);
            self.list.scroll_to_reveal_item(ix);
        }
    }

    pub fn scroll_to(&self, ix: usize) {
        if ix < self.count {
            self.uniform.scroll_to_item(ix, ScrollStrategy::Center);
            self.list.scroll_to(ListOffset { item_ix: ix, offset_in_item: px(0.0) });
        }
    }
}

pub fn widest_line<S: AsRef<str>>(lines: &[S]) -> usize {
    lines.iter().enumerate().max_by_key(|(_, l)| l.as_ref().len().min(super::code_select::LINE_SHOW_MAX + 1)).map_or(0, |(i, _)| i)
}

pub fn code_view<V: 'static>(
    id: &'static str,
    widest: usize,
    wrap: bool,
    scroll: &mut CodeScroll,
    cx: &mut Context<V>,
    row: impl Fn(&mut V, usize, &mut Window, &mut Context<V>) -> AnyElement + 'static,
) -> AnyElement {
    let row = Rc::new(row);
    let count = scroll.count;
    let body = if wrap {
        let r = row.clone();
        list(scroll.list.clone(), cx.processor(move |this, ix: usize, window, cx| r(this, ix, window, cx))).size_full().into_any_element()
    } else {
        uniform_body(id, count, widest, scroll, cx, row)
    };
    let sb = bars(&scroll.src(wrap), &scroll.sb, px(0.0), (0.0, 0.0), theme(cx).is_dark());
    div().relative().size_full().child(body).children(sb).into_any_element()
}

fn uniform_body<V: 'static>(
    id: &'static str,
    count: usize,
    widest: usize,
    scroll: &CodeScroll,
    cx: &mut Context<V>,
    row: Rc<impl Fn(&mut V, usize, &mut Window, &mut Context<V>) -> AnyElement + 'static>,
) -> AnyElement {
    uniform_list(id, count, cx.processor(move |this, range: Range<usize>, window, cx| range.map(|ix| row(this, ix, window, cx)).collect::<Vec<_>>()))
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .with_width_from_item(Some(widest))
        .track_scroll(&scroll.uniform)
        .size_full()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_rows_follow_offset_and_clamp() {
        assert_eq!(visible_rows(0.0, 180.0, 18.0, 100), 0..10);
        assert_eq!(visible_rows(-90.0, 180.0, 18.0, 100), 5..15);
        assert_eq!(visible_rows(-1790.0, 180.0, 18.0, 100), 99..100);
        assert_eq!(visible_rows(0.0, 0.0, 18.0, 5), 0..1);
        assert_eq!(visible_rows(0.0, 50.0, 18.0, 0), 0..0);
    }

    #[test]
    fn widest_picks_longest() {
        assert_eq!(widest_line(&["a", "abcd", "ab"]), 1);
        assert_eq!(widest_line::<&str>(&[]), 0);
        let huge = "x".repeat(5_000_000);
        let mid = "y".repeat(super::super::code_select::LINE_SHOW_MAX + 1);
        assert_eq!(widest_line(&[mid.as_str(), huge.as_str()]), 1);
    }
}
