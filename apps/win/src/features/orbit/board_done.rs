use super::board_model;
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::machines::SessionRef;
use core_vm::derive::board::{DONE_VISIBLE, split_done};
use gpui::{AnyElement, Context, IntoElement, MouseButton, MouseDownEvent, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

pub fn footer_visible(total: usize) -> bool {
    total > DONE_VISIBLE
}

impl OrbitView {
    fn done_row(&self, pos: usize, cx: &mut Context<Self>) -> AnyElement {
        let (si, row) = &self.data.bview.done[pos];
        let s = &self.data.sessions[*si];
        let r = SessionRef::new(&s.machine, &s.id);
        let sel = self.selected.as_ref() == Some(&r);
        let title = self.card_title(&r, &row.title, cx);
        let (r1, r2, r3) = (r.clone(), r.clone(), r);
        let th = theme(cx);
        let project = crate::vm::share::name(cx, &row.project);
        let sub = match row.files {
            Some(n) => format!("{}, {}", project, t_args(cx, "board.done.files", &[("count", (n as u64).to_string())])),
            None => project,
        };
        kit::list_row(SharedString::from(format!("board-done-{}", board_model::skey(s))), sel, cx)
            .h(self.row_h())
            .child(self.track(&r3))
            .on_click(cx.listener(move |this, _, _, cx| this.select(Some(r1.clone()), cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu_mouse(r2.clone(), ev.position, cx)))
            .child(kit::mono(SharedString::from(row.time.clone()), Tone::Tertiary, cx).flex_none().w(Size::BOARD_STRIP))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(title.text_color(th.ink))
                    .child(kit::truncate(SharedString::from(sub)).text_color(th.ink_faint).text_size(crate::ui::tokens::Type::SM)),
            )
            .into_any_element()
    }

    fn done_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let total = self.data.bview.done.len();
        let expanded = self.ui.done_expanded;
        let label = if expanded { t(cx, "board.done.less") } else { t_args(cx, "board.done.more", &[("count", (total - DONE_VISIBLE).to_string())]) };
        div()
            .h(self.row_h())
            .flex()
            .items_center()
            .px(Space::MD)
            .child(
                kit::button_sized("board-done-more", None, label, kit::ButtonKind::Ghost, kit::ButtonSize::Xs, true, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_done_expanded(cx))),
            )
            .into_any_element()
    }

    pub(super) fn done_list(&self, cx: &Context<Self>) -> AnyElement {
        let total = self.data.bview.done.len();
        if total == 0 {
            return kit::caption(t(cx, "orbit.board.empty"), cx).px(Space::MD).py(Space::SM).into_any_element();
        }
        let split = split_done(&self.data.bview.done, self.ui.done_expanded, DONE_VISIBLE);
        let shown = split.shown.len();
        let items = shown + usize::from(footer_visible(total));
        uniform_list(
            "board-done",
            items,
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range.map(|i| if i < shown { this.done_row(i, cx) } else { this.done_footer(cx) }).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.ui.scrolls[3])
        .flex_1()
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_shows_only_when_more_than_visible() {
        assert!(!footer_visible(3));
        assert!(footer_visible(4));
        assert!(!footer_visible(0));
    }
}
