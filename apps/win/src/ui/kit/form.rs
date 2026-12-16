use super::text::{Tone, body, caption, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::{mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, relative};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dismiss;

pub fn switch(id: impl Into<ElementId>, on: bool, enabled: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let track = if on { th.ink } else { th.line_strong };
    let knob = div().size(Size::SWITCH_KNOB).rounded_full().bg(if on { th.canvas } else { th.surface });
    let d = div().id(id).w(Size::SWITCH_W).h(Size::SWITCH_H).flex_none().flex().items_center().px(Space::XXS).rounded_full().bg(track).when(on, |d| d.justify_end()).child(knob);
    if enabled { d.cursor_pointer() } else { d.opacity(0.45).cursor_not_allowed() }
}

pub fn checkbox(id: impl Into<ElementId>, on: bool, enabled: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let d = div().id(id).size(Size::CHECK).flex_none().flex().items_center().justify_center().rounded(shape::radius(Corner::Tag, cx));
    let d = if on {
        d.bg(th.ink).child(icon(Icon::Check, Tone::Primary, cx).size(Size::CHECK_ICON).text_color(th.canvas))
    } else {
        d.border_1().border_color(th.line_strong).bg(th.surface)
    };
    if enabled { d.cursor_pointer() } else { d.opacity(0.45).cursor_not_allowed() }
}

pub fn progress(frac: f32, tone: Tone, cx: &App) -> Div {
    let th = theme(cx);
    div().w_full().h(Size::METER_H).rounded_full().bg(th.line_strong).overflow_hidden().child(div().h_full().w(relative(frac.clamp(0.0, 1.0))).bg(tone.color(th)))
}

pub fn bar(frac: f32, tone: Tone, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex_1()
        .h(Size::BAR_H)
        .rounded(shape::radius(Corner::Tag, cx))
        .bg(mix(th.surface, th.line_strong, 0.5))
        .overflow_hidden()
        .child(div().h_full().w(relative(frac.clamp(0.0, 1.0))).bg(tone.color(th)))
}

pub fn setting_row(label: impl Into<SharedString>, hint: Option<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    let mut text = div().flex_1().min_w_0().flex().flex_col().child(body(label, cx));
    if let Some(h) = hint {
        text = text.child(caption(h, cx));
    }
    div().flex().items_center().justify_between().gap(Space::XL).min_h(Size::OPTION_COMPACT).py(Space::XXS).child(text).child(control)
}

pub fn section(title: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div().flex().flex_col().gap(Space::XS).child(div().text_size(Type::SM).font_weight(FontWeight::SEMIBOLD).text_color(th.ink_muted).child(title.into()))
}

pub fn table_head(cx: &App) -> Div {
    let th = theme(cx);
    div().flex().items_center().gap(Space::MD).h(Size::GROUP_HEAD).px(Space::MD).border_b_1().border_color(th.line).text_size(Type::XS).text_color(th.ink_faint)
}

pub fn table_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let d = div().id(id).flex().items_center().gap(Space::MD).min_h(Size::ROW).px(Space::MD).border_b_1().border_color(th.line).text_size(Type::SM).hover(move |s| s.bg(hover));
    if selected { d.bg(th.fill) } else { d }
}

pub fn cell(w: gpui::Pixels) -> Div {
    div().w(w).flex_none().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis()
}

pub fn stat(label: impl Into<SharedString>, value: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .flex_col()
        .gap(Space::XXS)
        .min_w(Size::STAT_MIN)
        .p(Space::LG)
        .rounded(shape::radius(Corner::Card, cx))
        .border_1()
        .border_color(th.line)
        .bg(th.surface)
        .child(caption(label, cx))
        .child(div().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(value.into()))
}

pub fn notice(text: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .items_center()
        .gap(Space::MD)
        .p(Space::MD)
        .rounded(shape::radius(Corner::Control, cx))
        .bg(th.fill)
        .text_size(Type::SM)
        .text_color(th.ink_muted)
        .child(icon(Icon::Info, Tone::Tertiary, cx))
        .child(text.into())
}

pub fn modal(cx: &App) -> Div {
    let th = theme(cx);
    super::surface::panel(super::surface::Elevation::Floating, cx).bg(th.raised).rounded(shape::radius(Corner::Dialog, cx)).flex().flex_col().overflow_hidden()
}

pub fn modal_head(ic: Icon, title: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::MD)
        .px(Space::X3L)
        .h(Size::PAGE_HEAD)
        .border_b_1()
        .border_color(th.line)
        .child(icon(ic, Tone::Secondary, cx))
        .child(div().flex_1().min_w_0().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(title.into()))
}

pub fn modal_foot(cx: &App) -> Div {
    let th = theme(cx);
    div().flex().flex_none().items_center().justify_end().gap(Space::MD).px(Space::X3L).py(Space::LG).border_t_1().border_color(th.line)
}

pub fn heat_cell(level: u8, cx: &App) -> Div {
    let th = theme(cx);
    let c = if level == 0 { th.fill } else { mix(th.fill, th.working, 0.25 * f32::from(level.min(4))) };
    div().size(Size::HEAT_CELL).flex_none().rounded(shape::radius(Corner::Tag, cx)).bg(c)
}

pub fn tile(group: usize, selected: bool, cx: &App) -> Div {
    let th = theme(cx);
    let base = [th.working, th.waiting, th.done, th.error, th.accent, th.ink_faint, th.ink_muted][group % 7];
    let fill = mix(th.surface, base, if selected { 0.7 } else { 0.38 });
    div().absolute().overflow_hidden().bg(fill).border_1().border_color(th.canvas).px(Space::XS).text_size(Type::XS).text_color(th.ink)
}
