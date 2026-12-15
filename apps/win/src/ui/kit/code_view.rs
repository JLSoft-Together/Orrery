use crate::ui::tokens::Size;
use gpui::{AnyElement, Context, ListAlignment, ListHorizontalSizingBehavior, ListState, ScrollStrategy, UniformListScrollHandle, Window, list, prelude::*, uniform_list};
use std::ops::Range;
use std::rc::Rc;

pub struct CodeScroll {
    uniform: UniformListScrollHandle,
    list: ListState,
    count: usize,
}

impl Default for CodeScroll {
    fn default() -> Self {
        CodeScroll { uniform: UniformListScrollHandle::new(), list: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST), count: 0 }
    }
}

impl CodeScroll {
    pub fn sync(&mut self, count: usize) {
        if self.count != count {
            self.count = count;
            self.list.reset(count);
        }
    }

    pub fn scroll_to(&self, ix: usize) {
        if ix < self.count {
            self.uniform.scroll_to_item(ix, ScrollStrategy::Center);
            self.list.scroll_to_reveal_item(ix);
        }
    }
}

pub fn widest_line<S: AsRef<str>>(lines: &[S]) -> usize {
    lines.iter().enumerate().max_by_key(|(_, l)| l.as_ref().len()).map_or(0, |(i, _)| i)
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
    if wrap {
        let r = row.clone();
        return list(scroll.list.clone(), cx.processor(move |this, ix: usize, window, cx| r(this, ix, window, cx))).size_full().into_any_element();
    }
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
    fn widest_picks_longest() {
        assert_eq!(widest_line(&["a", "abcd", "ab"]), 1);
        assert_eq!(widest_line::<&str>(&[]), 0);
    }
}
