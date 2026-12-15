use super::render::{provider_icon, status_text};
use super::view::OrbitView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use crate::vm::board::BoardColumn;
use crate::vm::machines::SessionRef;
use crate::vm::tree::age_label;
use gpui::{AnyElement, Context, FontWeight, IntoElement, MouseButton, MouseDownEvent, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

impl OrbitView {
    fn board_card(&self, c: BoardColumn, row: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(&si) = self.data.board.column(c).get(row) else { return div().into_any_element() };
        let s = &self.data.sessions[si];
        let r = SessionRef::new(&s.machine, &s.id);
        let sel = self.selected.as_ref() == Some(&r);
        let snoozed = self.data.snoozed.contains(&s.id);
        let (r1, r2) = (r.clone(), r);
        let th = theme(cx);
        let age = kit::caption(s.idle_secs.map(age_label).unwrap_or_default(), cx).flex_none();
        let title = kit::truncate(SharedString::from(s.title.clone())).text_color(th.ink).font_weight(FontWeight::MEDIUM);
        let mut card = kit::status_row(SharedString::from(format!("board-{}-{}", c.index(), s.id)), s.status, sel, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.select(Some(r1.clone()), cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu(r2.clone(), ev.position, cx)));
        let marks = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .when(s.pinned, |d| d.child(kit::icon(Icon::Pin, Tone::Accent, cx)))
            .when(snoozed, |d| d.child(kit::icon(Icon::Snooze, Tone::Tertiary, cx)))
            .when(s.note.is_some(), |d| d.child(kit::icon(Icon::Comment, Tone::Tertiary, cx)));
        if self.board_compact {
            card = card.child(kit::status_icon(s.status, cx)).child(title).child(marks).child(age);
            return card.into_any_element();
        }
        let line1 = div().flex().items_center().gap(Space::SM).min_w_0().child(kit::status_icon(s.status, cx)).child(title).child(marks);
        let line2 = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .min_w_0()
            .text_size(Type::SM)
            .child(kit::icon(provider_icon(s.provider), Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(s.project.clone())).text_color(th.ink_faint))
            .child(kit::status_label(s.status, status_text(s, cx), cx).max_w(Size::STATUS_W).overflow_hidden())
            .child(age);
        card.h(Size::BOARD_CARD - Space::XS).flex_col().items_stretch().justify_center().gap(Space::XS).py(Space::XS).child(line1).child(line2).into_any_element()
    }

    fn column_head(&self, c: BoardColumn, n: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let st = c.status();
        let collapse = n == 0 && self.open_columns.contains(&c);
        div()
            .h(Size::GROUP_HEAD)
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .child(kit::status_label(st, t(cx, c.key()), cx))
            .child(div().flex_1())
            .child(kit::count(n, cx))
            .when(collapse, |d| {
                d.child(
                    kit::icon_button(SharedString::from(format!("board-fold-{}", c.index())), Icon::ChevronRight, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_column(c, cx))),
                )
            })
    }

    fn column_strip(&self, c: BoardColumn, cx: &mut Context<Self>) -> AnyElement {
        let st = c.status();
        let th = theme(cx);
        let hover = th.hover;
        div()
            .id(SharedString::from(format!("board-strip-{}", c.index())))
            .w(Size::BOARD_STRIP)
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Space::SM)
            .py(Space::MD)
            .rounded(Radius::CONTROL)
            .border_1()
            .border_color(th.line)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .tooltip(kit::tip(t(cx, c.key())))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_column(c, cx)))
            .child(kit::status_icon(st, cx))
            .child(kit::count(0, cx))
            .into_any_element()
    }

    fn column(&self, c: BoardColumn, cx: &mut Context<Self>) -> AnyElement {
        let n = self.data.board.column(c).len();
        if n == 0 && !self.open_columns.contains(&c) {
            return self.column_strip(c, cx);
        }
        let th = theme(cx);
        let body: AnyElement = if n == 0 {
            kit::caption(t(cx, "orbit.board.empty"), cx).px(Space::MD).py(Space::SM).into_any_element()
        } else {
            uniform_list(
                SharedString::from(format!("board-col-{}", c.index())),
                n,
                cx.processor(move |this, range: Range<usize>, _, cx| range.map(|i| this.board_card(c, i, cx)).collect::<Vec<_>>()),
            )
            .flex_1()
            .into_any_element()
        };
        div()
            .flex_1()
            .min_w(Size::BOARD_COL_MIN)
            .h_full()
            .flex()
            .flex_col()
            .rounded(Radius::CONTROL)
            .border_1()
            .border_color(th.line)
            .bg(th.surface)
            .p(Space::XS)
            .child(self.column_head(c, n, cx))
            .child(body)
            .into_any_element()
    }

    pub(super) fn board_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut row = div().id("orbit-board").flex_1().min_h_0().flex().gap(Space::MD).p(Space::MD).overflow_x_hidden();
        for c in BoardColumn::ALL {
            row = row.child(self.column(c, cx));
        }
        row.into_any_element()
    }
}
