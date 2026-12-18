use crate::ui::theme::theme;
use crate::ui::tokens::parts::CommitFile;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, Pixels, Stateful, div, prelude::*};

pub(super) fn left_pad(depth: u8) -> Pixels {
    CommitFile::PAD_L + crate::ui::kit::indent(depth) - Space::XS
}

pub(super) fn commit_row(id: impl Into<ElementId>, selected: bool, depth: u8, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let tint = th.fill.opacity(CommitFile::TINT_ALPHA);
    let d = div()
        .id(id)
        .h(Size::LOG_ROW)
        .w_full()
        .flex()
        .items_center()
        .gap(Space::SM)
        .py(CommitFile::PAD_Y)
        .pl(left_pad(depth))
        .pr(Space::MD)
        .border_l(CommitFile::EDGE)
        .border_color(th.line.opacity(CommitFile::EDGE_ALPHA))
        .rounded_none()
        .text_size(Type::SM)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer();
    if selected { d.bg(th.extra.rail_selected).text_color(th.ink) } else { d.bg(tint).text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}
