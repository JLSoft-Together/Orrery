use super::text::{Tone, icon};
use crate::ui::i18n::t;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::PaneHead;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::status::Status;
use gpui::{App, Div, ElementId, FontWeight, SharedString, Stateful, Svg, div, prelude::*};

pub fn status_icon(status: Status, cx: &App) -> Svg {
    icon(status.icon(), Tone::Status(status), cx)
}

pub fn status_badge(status: Status, cx: &App) -> Div {
    status_label(status, t(cx, status.key()), cx)
}

pub fn status_label(status: Status, label: SharedString, cx: &App) -> Div {
    div().flex().flex_none().items_center().gap(Space::XS).text_size(Type::SM).text_color(status.color(theme(cx))).child(status_icon(status, cx)).child(label)
}

pub fn count(n: usize, cx: &App) -> Div {
    div().flex_none().text_size(Type::SM).text_color(theme(cx).ink_faint).child(n.to_string())
}

pub fn attention_badge(n: usize, cx: &App) -> Div {
    let th = theme(cx);
    let ink = if th.is_dark() { th.canvas } else { th.on_accent };
    div()
        .flex_none()
        .px(Space::SM)
        .h(Size::KBD)
        .flex()
        .items_center()
        .rounded_full()
        .bg(th.waiting)
        .text_color(ink)
        .text_size(Type::SM)
        .font_weight(FontWeight::SEMIBOLD)
        .child(n.to_string())
}

pub fn tag(content: impl Into<SharedString>, cx: &App) -> Div {
    tag_frame(cx).child(content.into())
}

pub fn tag_clip(id: impl Into<ElementId>, content: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let content = content.into();
    tag_frame(cx).id(id).max_w_full().child(div().min_w_0().overflow_hidden().text_ellipsis().child(content.clone())).tooltip(super::tip(content))
}

fn tag_frame(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex_none()
        .px(PaneHead::BADGE_PAD_X)
        .h(Size::TAG)
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(th.line)
        .text_color(th.ink_muted)
        .text_size(Type::X3S)
        .line_height(Type::X3S_LINE)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

pub fn dot(tone: Tone, cx: &App) -> Div {
    div().size(Size::DOT).flex_none().rounded_full().bg(tone.color(theme(cx)))
}

pub fn meter(pct: f64, tone: Tone, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .w(Size::METER_W)
        .h(Size::METER_H)
        .flex_none()
        .rounded_full()
        .bg(th.line_strong)
        .overflow_hidden()
        .child(div().h_full().w(gpui::relative((pct / 100.0).clamp(0.0, 1.0) as f32)).bg(tone.color(th)))
}
