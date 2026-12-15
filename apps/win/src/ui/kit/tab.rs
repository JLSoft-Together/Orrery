use super::surface::{Elevation, chrome_bar, shadow};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, SharedString, Stateful, div, prelude::*};

pub fn tab_strip(cx: &App) -> Div {
    chrome_bar(Size::TAB_STRIP, cx).border_b_1().border_color(theme(cx).line)
}

pub fn tab(id: impl Into<ElementId>, lead: impl IntoElement, label: impl Into<SharedString>, active: bool, close: Stateful<Div>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let d = div()
        .id(id)
        .h(Size::CONTROL)
        .max_w(Size::TAB_MAX)
        .min_w_0()
        .flex()
        .items_center()
        .gap(Space::SM)
        .px(Space::LG)
        .rounded_full()
        .border_1()
        .text_size(Type::SM)
        .cursor_pointer()
        .child(lead)
        .child(truncate(label))
        .child(close.child(icon(Icon::Close, Tone::Tertiary, cx)));
    if active {
        d.bg(th.raised).text_color(th.ink).border_color(th.line_strong).shadow(shadow(Elevation::Raised, cx))
    } else {
        d.text_color(th.ink_muted).border_color(gpui::transparent_black()).hover(move |s| s.bg(hover))
    }
}

pub fn pane_header(cx: &App) -> Div {
    let th = theme(cx);
    div().h(Size::PANE_HEAD).flex_none().flex().items_center().gap(Space::MD).px(Space::LG).border_b_1().border_color(th.line).text_size(Type::SM).text_color(th.ink_muted)
}

pub fn crumb_sep(cx: &App) -> Div {
    div().text_color(theme(cx).ink_faint).child("/")
}
