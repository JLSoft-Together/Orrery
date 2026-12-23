use super::surface::{Elevation, control_shadow, field_fill, focus_ring, focus_ring_in, native_look, panel};
use super::text::{Tone, caption, icon};
use super::e2e::{e2e_id, mark};
use super::toggle::{CheckState, check_mark, switch_mark};
use crate::ui::chrome::layer_shadow;
use crate::ui::icons::Icon;
use crate::ui::theme::{mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::{Button, Dialog, Field, SettingRow};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, Pixels, SharedString, Stateful, div, prelude::*, relative};
use ui_base::theme::extra::Layer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dismiss;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldSize {
    #[default]
    Lg,
    Md,
    Sm,
}

impl FieldSize {
    pub const ALL: [FieldSize; 3] = [FieldSize::Lg, FieldSize::Md, FieldSize::Sm];

    pub fn height(self) -> Pixels {
        match self {
            FieldSize::Lg => Field::SELECT_LG,
            FieldSize::Md => Field::SELECT_MD,
            FieldSize::Sm => Field::SELECT_SM,
        }
    }

    pub fn pad_x(self) -> Pixels {
        if self == FieldSize::Sm { Space::MD } else { Field::PAD_X }
    }

    pub fn text(self) -> Pixels {
        if self == FieldSize::Sm { Field::TEXT_SM } else { Field::TEXT }
    }

    pub fn line(self) -> Pixels {
        if self == FieldSize::Sm { Type::SM_LINE } else { Type::MD_LINE }
    }
}

pub fn field_look<E: Styled>(d: E, focused: bool, invalid: bool, cx: &App) -> E {
    let th = theme(cx);
    let (line, shadow) = match (focused, invalid) {
        (true, true) => (th.error, focus_ring_in(th.error)),
        (false, true) => (th.error, control_shadow(th)),
        (true, false) => (th.focus, focus_ring(th)),
        (false, false) => (th.line_strong, control_shadow(th)),
    };
    d.rounded(shape::radius(Corner::Control, cx)).border_1().border_color(line).bg(field_fill(th)).shadow(shadow)
}

pub fn switch(id: impl Into<ElementId>, on: bool, enabled: bool, cx: &App) -> Stateful<Div> {
    let id = id.into();
    let node = mark(e2e_id("switch", &id.to_string()), "switch").value(if on { "on" } else { "off" }).enabled(enabled);
    usable(switch_mark(on, false, false, cx).id(id).children(node), enabled)
}

pub fn switch_compact(id: impl Into<ElementId>, on: bool, enabled: bool, cx: &App) -> Stateful<Div> {
    let id = id.into();
    let node = mark(e2e_id("switch", &id.to_string()), "switch").value(if on { "on" } else { "off" }).enabled(enabled);
    usable(switch_mark(on, true, false, cx).id(id).children(node), enabled)
}

pub fn checkbox(id: impl Into<ElementId>, on: bool, enabled: bool, cx: &App) -> Stateful<Div> {
    let id = id.into();
    let node = mark(e2e_id("checkbox", &id.to_string()), "checkbox").value(if on { "on" } else { "off" }).enabled(enabled);
    usable(check_mark(if on { CheckState::On } else { CheckState::Off }, false, cx).id(id).children(node), enabled)
}

fn usable(d: Stateful<Div>, enabled: bool) -> Stateful<Div> {
    if enabled { d.cursor_pointer() } else { d.opacity(Button::DISABLED).cursor_not_allowed() }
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
    let th = theme(cx);
    let title = div().text_size(SettingRow::LABEL).line_height(SettingRow::LABEL_LINE).font_weight(FontWeight::MEDIUM).text_color(th.ink).child(label.into());
    let mut text = div().flex_1().min_w_0().flex().flex_col().gap(SettingRow::TEXT_GAP).child(title);
    if let Some(h) = hint {
        text = text.child(div().text_size(SettingRow::HINT).line_height(SettingRow::HINT_LINE).text_color(th.ink_faint).child(h));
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
    let base = if native_look(th) { div().border_1().border_color(th.extra.floating_line).shadow(layer_shadow(th, Layer::Dialog)) } else { panel(Elevation::Floating, cx) };
    base.bg(th.raised).text_color(th.ink).rounded(shape::radius(Corner::Dialog, cx)).flex().flex_col().overflow_hidden()
}

pub fn modal_head(_: Icon, title: impl Into<SharedString>, cx: &App) -> Div {
    let title = div().flex_1().min_w_0().text_size(Dialog::TITLE).line_height(Type::LG_LINE).font_weight(FontWeight::SEMIBOLD).text_color(theme(cx).ink).child(title.into());
    div().flex().flex_none().items_center().gap(Space::MD).px(Dialog::PAD).pt(Dialog::PAD).pb(Space::SM).child(title)
}

pub fn modal_foot(_: &App) -> Div {
    div().flex().flex_none().items_center().justify_end().gap(Space::MD).px(Dialog::PAD).pt(Space::XXL).pb(Dialog::PAD)
}

pub fn field_error(text: impl Into<SharedString>, cx: &App) -> Div {
    let tone = Tone::Status(crate::vm::status::Status::Error);
    div().flex().items_start().gap(Space::SM).text_size(Dialog::ERROR_TEXT).line_height(Type::BASE_LINE).text_color(theme(cx).error).child(icon(Icon::Error, tone, cx).mt(Space::XXS)).child(div().min_w_0().child(text.into()))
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
