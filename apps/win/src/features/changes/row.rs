use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, Stateful, div, prelude::*};

pub(super) fn file_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.extra.rail_hover;
    let d = div()
        .id(id)
        .h(Size::LOG_ROW)
        .w_full()
        .flex()
        .items_center()
        .gap(Space::XS)
        .pl(Space::MD)
        .pr(Space::XL)
        .rounded_none()
        .text_size(Type::SM)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer();
    if selected { d.bg(th.extra.rail_selected).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}
