use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use gpui::{App, Div, ElementId, Pixels, Stateful, div, prelude::*};

pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let d = div()
        .id(id)
        .h(Size::ROW)
        .w_full()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Space::MD)
        .rounded(Radius::CONTROL)
        .text_size(Type::BASE)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer();
    if selected { d.bg(th.fill_strong).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}

pub fn indent(depth: u8) -> Pixels {
    Space::MD + Size::INDENT * f32::from(depth.min(5))
}

pub fn fold_slot(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).size(Size::ICON).flex_none()
}
