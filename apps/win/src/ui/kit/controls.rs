use super::text::{Tone, icon};
use crate::ui::fonts;
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, kind: ButtonKind, enabled: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (bg, ink, border) = match (kind, enabled) {
        (_, false) => (th.fill, th.ink_faint, None),
        (ButtonKind::Primary, true) => (th.ink, th.canvas, None),
        (ButtonKind::Secondary, true) => (th.surface, th.ink, Some(th.line_strong)),
        (ButtonKind::Ghost, true) => (gpui::transparent_black(), th.ink_muted, None),
        (ButtonKind::Danger, true) => (th.error, th.canvas, None),
    };
    let hover = th.hover;
    let mut b = div().id(id).flex().flex_none().items_center().gap(Space::SM).h(Size::CONTROL).px(Space::XL).rounded(shape::radius(Corner::Control, cx)).bg(bg).text_color(ink).text_size(Type::SM);
    if let Some(c) = border {
        b = b.border_1().border_color(c);
    }
    if matches!(kind, ButtonKind::Primary | ButtonKind::Danger) {
        b = b.font_weight(FontWeight::SEMIBOLD);
    }
    if enabled {
        b = b.cursor_pointer().hover(move |s| if kind == ButtonKind::Primary { s.opacity(0.9) } else { s.bg(hover) });
    }
    if let Some(i) = ic {
        b = b.child(icon(i, if enabled && kind == ButtonKind::Primary { Tone::Primary } else { Tone::Tertiary }, cx).text_color(ink));
    }
    b.child(label.into())
}

pub fn icon_button(id: impl Into<ElementId>, ic: Icon, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    div().id(id).size(Size::KBD).flex().flex_none().items_center().justify_center().rounded(shape::radius(Corner::Tag, cx)).cursor_pointer().hover(move |s| s.bg(hover)).child(icon(
        ic,
        Tone::Tertiary,
        cx,
    ))
}

pub fn chip(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let mut d = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::SM)
        .h(Size::CHIP)
        .px(Space::MD)
        .rounded_full()
        .border_1()
        .border_color(th.line_strong)
        .bg(th.control)
        .text_color(th.ink_muted)
        .text_size(Type::SM);
    if let Some(i) = ic {
        d = d.child(icon(i, Tone::Secondary, cx));
    }
    d.child(label.into())
}

pub fn kbd(content: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex_none()
        .px(Space::SM)
        .h(Size::KBD)
        .flex()
        .items_center()
        .rounded(shape::radius(Corner::Tag, cx))
        .border_1()
        .border_color(th.line_strong)
        .bg(th.control)
        .text_color(th.ink_muted)
        .text_size(Type::SM)
        .font(fonts::mono())
        .child(content.into())
}

pub fn segmented(cx: &App) -> Div {
    let th = theme(cx);
    div().flex().flex_none().items_center().gap(Space::XXS).p(Space::XXS).rounded(shape::radius(Corner::Control, cx)).border_1().border_color(th.line_strong).bg(th.control)
}

pub fn segment(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let d = div().id(id).px(Space::MD).h(Size::SEG).flex().items_center().rounded(shape::radius(Corner::Tag, cx)).text_size(Type::SM).cursor_pointer().child(label.into());
    if on { d.bg(th.fill_strong).text_color(th.ink) } else { d.text_color(th.ink_faint).hover(move |s| s.bg(hover)) }
}

pub fn text_field(value: &str, placeholder: SharedString, focused: bool, cx: &App) -> Div {
    let th = theme(cx);
    let caret = div().w(Size::HAIRLINE).h(Type::MD).bg(if focused { th.ink } else { gpui::transparent_black() });
    let content = if value.is_empty() { div().text_color(th.ink_faint).child(placeholder) } else { div().text_color(th.ink).child(SharedString::from(value.to_owned())) };
    let row = div().flex().flex_1().min_w_0().items_center().overflow_hidden().whitespace_nowrap();
    let row = if value.is_empty() { row.child(caret).child(content) } else { row.child(content).child(caret) };
    div().flex().items_center().gap(Space::MD).h(Size::CONTROL).text_size(Type::MD).child(icon(Icon::Search, Tone::Tertiary, cx)).child(row)
}

pub fn toggle_button(id: impl Into<ElementId>, ic: Icon, on: bool, cx: &App) -> Stateful<Div> {
    let b = icon_button(id, ic, cx);
    if on { b.bg(theme(cx).fill_strong) } else { b }
}
