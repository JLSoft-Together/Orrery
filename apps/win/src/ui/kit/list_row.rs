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

pub const MAX_DEPTH: u8 = 6;

pub fn indent(depth: u8) -> Pixels {
    Space::XS + Space::TREE_INDENT * f32::from(depth.min(MAX_DEPTH))
}

pub fn fold_slot(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).size(Size::ICON).flex_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_indent_steps_by_token() {
        assert_eq!(indent(0), Space::XS);
        assert_eq!(indent(3) - indent(2), Space::TREE_INDENT);
        assert!(Space::TREE_INDENT >= Size::ICON - Space::XS && Space::TREE_INDENT <= Space::XL);
        assert_eq!(indent(9), indent(MAX_DEPTH));
    }
}
