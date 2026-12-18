use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Files;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, Hsla, Pixels, SharedString, Stateful, div, prelude::*, transparent_black};

pub const HEAD_LINE_ALPHA: f32 = 0.72;


pub fn heading_scale(level: usize) -> f32 {
    match level {
        0 | 1 => 1.85,
        2 => 1.4,
        3 => 1.15,
        4 => 1.0,
        _ => 0.92,
    }
}

pub fn heading_weight(level: usize) -> FontWeight {
    if level <= 1 { FontWeight::BOLD } else { FontWeight::SEMIBOLD }
}

pub const SELECTED_HOVER_MIX: f32 = 0.05;

pub fn selected_hover(selected: Hsla, ink: Hsla) -> Hsla {
    let a = (selected.a + SELECTED_HOVER_MIX).min(1.0);
    Hsla { h: selected.h, s: selected.s, l: selected.l + (ink.l - selected.l) * SELECTED_HOVER_MIX, a }
}

pub fn row_pad_left(depth: u8) -> Pixels {
    kit::indent(depth) - Space::XS + Files::ROW_PAD_X - Size::HAIRLINE
}

pub fn tree_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, ink) = (th.hover, th.ink);
    let d = div()
        .id(id)
        .h(Files::ROW_H)
        .w_full()
        .flex()
        .items_center()
        .gap(Files::ROW_GAP)
        .px(Files::ROW_PAD_X - Size::HAIRLINE)
        .border_1()
        .rounded(Files::ROW_RADIUS)
        .text_size(Files::ROW_TEXT)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer();
    if selected {
        let lift = selected_hover(th.extra.file_selected, th.ink);
        d.bg(th.extra.file_selected).border_color(th.line).text_color(th.ink).hover(move |s| s.bg(lift))
    } else {
        d.border_color(transparent_black()).text_color(th.ink_muted).hover(move |s| s.bg(hover).text_color(ink))
    }
}

pub fn tree_toolbar(name: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    div()
        .id("files-toolbar")
        .debug_selector(|| "files-toolbar".into())
        .h(Files::BAR_H)
        .flex_none()
        .flex()
        .items_center()
        .gap(Files::BAR_GAP)
        .px(Files::BAR_PAD_X)
        .child(kit::truncate(name).text_size(Files::BAR_TEXT).font_weight(FontWeight::MEDIUM).text_color(th.ink))
}

pub fn editor_head(cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    div()
        .id("files-head")
        .debug_selector(|| "files-head".into())
        .h(Files::HEAD_MIN_H)
        .flex_none()
        .flex()
        .items_center()
        .gap(Space::XS)
        .px(Files::HEAD_PAD_X)
        .py(Files::HEAD_PAD_Y)
        .bg(th.extra.editor_surface)
        .border_b_1()
        .border_color(th.line.opacity(HEAD_LINE_ALPHA))
        .text_size(Type::SM)
        .text_color(th.ink_muted)
}

pub fn head_path(path: impl Into<SharedString>, cx: &App) -> Div {
    kit::mono(path, kit::Tone::Secondary, cx).flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap()
}
