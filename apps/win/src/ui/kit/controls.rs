use super::button::{ButtonSize, TEXT_CONTRAST, ButtonState, frame, paint};
use super::e2e::{e2e_id, mark};
use super::surface::{control_shadow, native_look, own_radius};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, contrast_ratio, hsla_of, mix, readable, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::{Keycap, Segmented as Seg, Tip};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, Hsla, RenderImage, SharedString, Stateful, div, img, prelude::*};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, kind: ButtonKind, enabled: bool, cx: &App) -> Stateful<Div> {
    button_sized(id, ic, label, kind, ButtonSize::Md, enabled, cx)
}

pub fn button_sized(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, kind: ButtonKind, size: ButtonSize, enabled: bool, cx: &App) -> Stateful<Div> {
    let p = paint(kind, if enabled { ButtonState::Default } else { ButtonState::Disabled }, theme(cx));
    let (id, label) = (id.into(), label.into());
    let node = mark(e2e_id("button", &id.to_string()), "button").label(label.clone()).enabled(enabled);
    let b = live(frame(size, &p, false, ic.is_some(), cx).id(id), kind, enabled, cx);
    b.children(ic.map(|i| icon(i, Tone::Tertiary, cx).size(size.icon()).text_color(p.ink))).child(label).children(node)
}

pub fn icon_button(id: impl Into<ElementId>, ic: Icon, cx: &App) -> Stateful<Div> {
    icon_button_sized(id, ic, ButtonSize::Xs, cx)
}

pub fn icon_button_sized(id: impl Into<ElementId>, ic: Icon, size: ButtonSize, cx: &App) -> Stateful<Div> {
    let p = paint(ButtonKind::Ghost, ButtonState::Default, theme(cx));
    let id = id.into();
    let node = mark(e2e_id("button", &id.to_string()), "button");
    live(frame(size, &p, true, true, cx).id(id), ButtonKind::Ghost, true, cx).child(icon(ic, Tone::Tertiary, cx).size(size.icon())).children(node)
}

pub fn image_button(id: impl Into<ElementId>, image: Option<Arc<RenderImage>>, fallback: Icon, label: SharedString, cx: &App) -> Stateful<Div> {
    let p = paint(ButtonKind::Ghost, ButtonState::Default, theme(cx));
    let (id, size) = (id.into(), ButtonSize::Sm);
    let node = mark(e2e_id("button", &id.to_string()), "button").label(label);
    let glyph = match image {
        Some(i) => img(i).size(size.icon()).into_any_element(),
        None => icon(fallback, Tone::Tertiary, cx).size(size.icon()).into_any_element(),
    };
    live(frame(size, &p, true, true, cx).id(id), ButtonKind::Ghost, true, cx).child(glyph).children(node)
}

fn live(b: Stateful<Div>, kind: ButtonKind, enabled: bool, cx: &App) -> Stateful<Div> {
    let b = b.tooltip_show_delay(Tip::DELAY);
    if !enabled {
        return b.cursor_not_allowed();
    }
    let th = theme(cx);
    let [hover, pressed, focus] = [ButtonState::Hover, ButtonState::Pressed, ButtonState::FocusVisible].map(|s| paint(kind, s, th));
    b.cursor_pointer()
        .hover(move |s| s.bg(hover.bg).text_color(hover.ink))
        .active(move |s| s.bg(pressed.bg).text_color(pressed.ink))
        .focus_visible(move |s| s.border_color(focus.border).shadow(focus.shadow))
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
        .text_size(Type::SM)
        .line_height(Type::SM_LINE)
        .font_weight(FontWeight::MEDIUM)
        .tooltip_show_delay(Tip::DELAY);
    if let Some(i) = ic {
        d = d.child(icon(i, Tone::Secondary, cx));
    }
    d.child(label.into())
}

fn keycap(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(own_radius(Keycap::RADIUS, Corner::Tag, cx))
        .border_1()
        .border_color(th.line_strong.opacity(0.8))
        .bg(th.control.opacity(0.7))
        .text_color(th.ink_muted)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

pub fn kbd(content: impl Into<SharedString>, cx: &App) -> Div {
    keycap(cx).h(Keycap::H).min_w(Keycap::MIN_W).px(Keycap::PAD_X).text_size(Keycap::TEXT).line_height(Type::SM_LINE).child(content.into())
}

pub fn kbd_compact(content: impl Into<SharedString>, cx: &App) -> Div {
    keycap(cx).px(Keycap::PAD_X_SM).text_size(Keycap::TEXT_SM).line_height(Type::X2S_LINE).child(content.into())
}

pub fn segmented(cx: &App) -> Div {
    let track = hsla_of(theme(cx).tokens.seg_track);
    div().flex().flex_none().items_center().h(Seg::H).p(Seg::PAD).rounded(own_radius(Seg::RADIUS, Corner::Control, cx)).bg(track)
}

pub fn segment(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, cx: &App) -> Stateful<Div> {
    segment_look(div().id(id), on, cx).cursor_pointer().child(label.into())
}

pub fn segment_ink(th: &Theme) -> Hsla {
    let track = hsla_of(th.tokens.seg_track);
    let under = mix(th.raised, Hsla { a: 1.0, ..track }, track.a);
    if contrast_ratio(th.ink_muted, under) >= TEXT_CONTRAST { th.ink_muted } else { readable(th.ink_muted, under, TEXT_CONTRAST) }
}

pub fn segment_look(d: Stateful<Div>, on: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let ink = th.ink;
    let d = d
        .h(Seg::CELL)
        .flex_none()
        .px(Space::MD)
        .flex()
        .items_center()
        .justify_center()
        .rounded(shape::radius(if native_look(th) { Corner::Control } else { Corner::Tag }, cx))
        .text_size(Type::SM)
        .line_height(Type::SM_LINE)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap();
    if on {
        d.bg(hsla_of(th.tokens.seg_thumb)).text_color(hsla_of(th.tokens.seg_on_ink)).shadow(control_shadow(th))
    } else {
        d.text_color(segment_ink(th)).hover(move |s| s.text_color(ink))
    }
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
