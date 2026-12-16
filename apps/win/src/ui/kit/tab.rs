use super::surface::chrome_bar;
use crate::ui::chrome::pane_of;
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::shape;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, SharedString, Stateful, div, prelude::*};

pub fn tab_strip(cx: &App) -> Div {
    chrome_bar(Size::TAB_STRIP, cx).border_b_1().border_color(theme(cx).line)
}

pub fn tab(id: impl Into<ElementId>, lead: impl IntoElement, label: impl Into<SharedString>, active: bool, close: Stateful<Div>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = pane_of(cx).colors.tab_hover;
    let d = div()
        .id(id)
        .h(shape::tab_h(cx))
        .max_w(Size::TAB_MAX)
        .min_w_0()
        .flex()
        .items_center()
        .gap(Space::SM)
        .px(Space::LG)
        .rounded_full()
        .text_size(Type::SM)
        .cursor_pointer()
        .child(lead)
        .child(truncate(label))
        .child(close.child(icon(Icon::Close, Tone::Tertiary, cx)));
    if active {
        let pane = pane_of(cx);
        d.bg(pane.colors.tab_active).text_color(th.ink).border(gpui::px(f32::from(pane.geom.border_w))).border_color(pane.colors.border)
    } else {
        d.text_color(th.ink_muted).hover(move |s| s.bg(hover))
    }
}

pub fn pane_header(cx: &App) -> Div {
    let th = theme(cx);
    div().h(shape::pane_head_h(cx)).flex_none().flex().items_center().gap(Space::MD).px(Space::LG).border_b_1().border_color(th.line).text_size(Type::SM).text_color(th.ink_muted)
}

pub fn crumb_sep(cx: &App) -> Div {
    div().text_color(theme(cx).ink_faint).child("/")
}
