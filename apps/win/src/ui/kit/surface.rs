use super::text::{Tone, caption, heading, icon_lg};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, BoxShadow, Div, ElementId, SharedString, Stateful, div, point, prelude::*, relative};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    Hairline,
    Raised,
    Floating,
}

pub fn shadow(e: Elevation, cx: &App) -> Vec<BoxShadow> {
    let c = theme(cx).shadow;
    match e {
        Elevation::Hairline => Vec::new(),
        Elevation::Raised => {
            if let Some(custom) = shape::card_shadow(cx) {
                return custom;
            }
            vec![BoxShadow { color: c.opacity(0.5), offset: point(gpui::px(0.0), gpui::px(1.0)), blur_radius: gpui::px(2.0), spread_radius: gpui::px(0.0), inset: false }]
        }
        Elevation::Floating => vec![BoxShadow { color: c, offset: point(gpui::px(0.0), gpui::px(12.0)), blur_radius: gpui::px(36.0), spread_radius: gpui::px(0.0), inset: false }],
    }
}

pub fn panel(e: Elevation, cx: &App) -> Div {
    let th = theme(cx);
    let (bg, radius) = match e {
        Elevation::Hairline => (th.surface, shape::radius(Corner::Card, cx)),
        Elevation::Raised => (th.raised, shape::radius(Corner::Card, cx)),
        Elevation::Floating => (th.control, shape::radius(Corner::Card, cx)),
    };
    div().rounded(radius).border_1().border_color(if e == Elevation::Floating { th.line_strong } else { th.line }).bg(bg).shadow(shadow(e, cx))
}

pub fn chrome_bar(height: gpui::Pixels, cx: &App) -> Div {
    let th = theme(cx);
    div().h(height).flex_none().flex().items_center().gap(Space::XS).px(Space::MD).bg(th.chrome)
}

pub fn split_divider(cx: &App) -> Div {
    div().w(Size::HAIRLINE).h_full().flex_none().bg(theme(cx).line)
}

pub fn rule(cx: &App) -> Div {
    div().h(Size::HAIRLINE).w_full().flex_none().bg(theme(cx).line)
}

pub fn vrule(cx: &App) -> Div {
    div().w(Size::HAIRLINE).h(Size::ICON).flex_none().bg(theme(cx).line)
}

pub fn scrim(cx: &App) -> Div {
    div().absolute().inset_0().bg(theme(cx).scrim)
}

pub fn popover(cx: &App) -> Div {
    panel(Elevation::Floating, cx).p(Space::XS).flex().flex_col()
}

pub fn menu_item(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let pressed = theme(cx).fill_strong;
    super::list_row::list_row(id, selected, cx).active(move |s| s.bg(pressed))
}

pub fn banner(ic: Icon, status: crate::vm::status::Status, cx: &App) -> Div {
    let th = theme(cx);
    let c = status.color(th);
    div()
        .min_h(Size::BANNER)
        .flex_none()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Space::XL)
        .py(Space::XS)
        .rounded(shape::radius(Corner::Control, cx))
        .border_1()
        .border_color(crate::ui::theme::mix(th.line, c, 0.5))
        .bg(crate::ui::theme::mix(th.surface, c, super::list_row::ATTENTION_TINT))
        .text_size(crate::ui::tokens::Type::SM)
        .text_color(th.ink)
        .child(super::text::icon(ic, Tone::Status(status), cx))
}

pub fn menu_section(label: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    let label: SharedString = label.into();
    shape::label(&label, cx).text_size(Type::SM).text_color(th.ink_faint).px(Space::MD).pt(Space::MD).pb(Space::XXS)
}

pub fn empty_state(ic: Icon, title: SharedString, body: SharedString, cx: &App) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(Space::MD)
        .p(Space::X4L)
        .child(icon_lg(ic, Tone::Tertiary, cx))
        .child(heading(title, cx))
        .child(caption(body, cx).max_w(Size::EMPTY_MAX).text_center().text_color(theme(cx).ink_muted))
}

pub fn shimmer(rows: usize, cx: &App) -> Div {
    let th = theme(cx);
    let widths = [0.72, 0.55, 0.64, 0.48, 0.6];
    div().flex().flex_col().gap(Space::SM).p(Space::MD).children((0..rows).map(|i| {
        div()
            .h(Size::CHIP)
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(div().size(Size::ICON).rounded_full().bg(th.fill))
            .child(div().h(Space::LG).w(relative(widths[i % widths.len()])).rounded(shape::radius(Corner::Tag, cx)).bg(th.fill))
    }))
}

pub fn sidebar(cx: &App) -> Div {
    sidebar_w(Size::RAIL, cx)
}

pub fn sidebar_w(width: gpui::Pixels, cx: &App) -> Div {
    let th = theme(cx);
    div().w(width).flex_none().h_full().flex().flex_col().p(Space::MD).gap(Space::XXS).bg(th.chrome).border_r_1().border_color(th.line)
}

pub fn canvas_fill(cx: &App) -> Div {
    div().size_full().font(crate::ui::fonts::ui()).bg(theme(cx).canvas).text_color(theme(cx).ink)
}
