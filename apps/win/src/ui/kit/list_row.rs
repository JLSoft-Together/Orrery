use crate::ui::theme::{mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::status::Status;
use super::e2e::{e2e_id, mark};
use gpui::{App, Div, ElementId, Pixels, SharedString, Stateful, div, prelude::*};

pub const ATTENTION_TINT: f32 = 0.12;

pub fn attention(status: Status) -> bool {
    matches!(status, Status::Waiting | Status::Error)
}

pub fn status_row(id: impl Into<ElementId>, status: Status, selected: bool, cx: &App) -> Stateful<Div> {
    let row = list_row(id, selected, cx);
    if !attention(status) {
        return row;
    }
    let th = theme(cx);
    let tint = mix(th.surface, status.color(th), if selected { ATTENTION_TINT * 2.0 } else { ATTENTION_TINT });
    row.bg(tint).text_color(th.ink)
}

pub fn row(name: &str, label: impl Into<SharedString>, selected: bool, cx: &App) -> Stateful<Div> {
    let id = e2e_id("row", name);
    list_row(id.clone(), selected, cx).children(mark(id, "option").label(label))
}

pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let d = div()
        .id(id)
        .h(shape::row_h(cx))
        .w_full()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Space::MD)
        .rounded(shape::radius(Corner::Control, cx))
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
