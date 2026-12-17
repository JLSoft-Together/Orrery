use super::surface::{Elevation, shadow};
use crate::ui::chrome::hairline;
use super::text::{Tone, icon, icon_lg, mono};
use crate::ui::icons::Icon;
use crate::ui::theme::{mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::{Badge, Tip};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*};

pub fn card(tint: Option<Tone>, cx: &App) -> Div {
    let th = theme(cx);
    let bg = tint.map_or(th.raised, |t| mix(th.raised, t.color(th), 0.08));
    div().flex().flex_col().gap(Space::MD).px(Space::XL).py(Space::LG).rounded(shape::radius(Corner::Card, cx)).border_1().border_color(hairline(th)).bg(bg).shadow(shadow(Elevation::Raised, cx))
}

pub fn code_block(content: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    mono(content, Tone::Primary, cx).px(Space::LG).py(Space::SM).rounded(shape::radius(Corner::Control, cx)).border_1().border_color(th.line).bg(th.canvas).overflow_hidden().text_ellipsis()
}

pub fn filter_chip(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, count: Option<usize>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let mut d = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::SM)
        .h(Size::CHIP)
        .px(Space::LG)
        .rounded_full()
        .border_1()
        .border_color(th.line_strong)
        .text_size(Type::SM)
        .line_height(Type::SM_LINE)
        .font_weight(FontWeight::MEDIUM)
        .tooltip_show_delay(Tip::DELAY)
        .cursor_pointer();
    d = if selected { d.bg(th.fill_strong).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) };
    if let Some(i) = ic {
        d = d.child(icon(i, if selected { Tone::Primary } else { Tone::Secondary }, cx));
    }
    d = d.child(label.into());
    if let Some(n) = count {
        d = d.child(div().text_color(th.ink_faint).child(n.to_string()));
    }
    d
}

pub fn tone_chip(ic: Option<Icon>, label: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    let c = tone.color(theme(cx));
    let mut d = div().flex().flex_none().items_center().gap(Space::XS).h(Type::SM_LINE + Badge::PAD_Y * 2.0 + Size::HAIRLINE * 2.0).px(Badge::PAD_X).rounded_full().border_1().border_color(c).text_color(c).text_size(Badge::TEXT).line_height(Type::SM_LINE).whitespace_nowrap();
    if let Some(i) = ic {
        d = d.child(icon(i, tone, cx).size(Space::XL));
    }
    d.child(div().font_weight(FontWeight::MEDIUM).child(label.into()))
}

pub fn page_header(ic: Icon, title: impl Into<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .h(Size::PAGE_HEAD)
        .flex_none()
        .flex()
        .items_center()
        .gap(Space::LG)
        .px(Space::XXL)
        .bg(th.chrome)
        .border_b_1()
        .border_color(th.line)
        .child(icon_lg(ic, Tone::Secondary, cx).size(Size::ICON))
        .child(div().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(title.into()))
}

pub fn group_header(ic: Icon, cx: &App) -> Div {
    let th = theme(cx);
    div().h(Size::GROUP_HEAD).flex().items_center().gap(Space::MD).text_size(Type::SM).text_color(th.ink_muted).whitespace_nowrap().child(icon(ic, Tone::Secondary, cx))
}

pub fn strong(content: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).text_color(tone.color(theme(cx))).child(content.into())
}

pub fn button_row() -> Div {
    div().flex().flex_wrap().items_center().gap(Space::SM)
}
