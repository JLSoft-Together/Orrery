use super::controls::kbd;
use super::surface::{Elevation, panel};
use super::text::{Tone, caption, icon, icon_lg};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use gpui::{AnyElement, App, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*};

pub fn dialog(ic: Icon, title: impl Into<SharedString>, body: impl IntoElement, footer: impl IntoElement, cx: &App) -> Div {
    let th = theme(cx);
    let head = div()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Space::X3L)
        .py(Space::XXL)
        .border_b_1()
        .border_color(th.line)
        .child(icon_lg(ic, Tone::Secondary, cx).size(Size::ICON))
        .child(div().flex_1().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(title.into()))
        .child(kbd("Esc", cx));
    let foot = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::MD)
        .px(Space::X3L)
        .py(Space::XL)
        .border_t_1()
        .border_color(th.line)
        .text_size(Type::SM)
        .text_color(th.ink_faint)
        .child(footer);
    panel(Elevation::Floating, cx)
        .bg(th.raised)
        .rounded(Radius::DIALOG)
        .w(Size::DIALOG)
        .flex()
        .flex_col()
        .child(head)
        .child(div().flex().flex_col().gap(Space::XXL).px(Space::X3L).py(Space::XXL).child(body))
        .child(foot)
}

pub fn field_group(label: impl Into<SharedString>, content: impl IntoElement, cx: &App) -> Div {
    div().flex().flex_col().gap(Space::SM).min_w_0().child(caption(label, cx)).child(content)
}

pub fn radio(on: bool, cx: &App) -> Div {
    let th = theme(cx);
    let d = div().size(Size::RADIO).flex_none().rounded_full();
    if on { d.border_4().border_color(th.ink) } else { d.border_1().border_color(th.line_strong) }
}

pub struct OptionSpec {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub selected: bool,
    pub disabled: bool,
    pub compact: bool,
}

pub fn option_card(id: impl Into<ElementId>, spec: OptionSpec, leading: Option<Icon>, trailing: Option<AnyElement>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let mut d = div()
        .id(id)
        .flex()
        .items_center()
        .gap(Space::LG)
        .px(Space::XL)
        .py(Space::XS)
        .min_h(if spec.compact { Size::OPTION_COMPACT } else { Size::OPTION })
        .rounded(if spec.compact { Radius::CONTROL } else { Radius::CARD })
        .bg(th.surface)
        .text_size(Type::BASE)
        .text_color(th.ink);
    d = if spec.selected { d.border_2().border_color(th.ink) } else { d.border_1().border_color(th.line_strong) };
    d = if spec.disabled { d.opacity(0.55).cursor_not_allowed() } else { d.cursor_pointer().hover(move |s| s.bg(hover)) };
    if !spec.compact {
        d = d.child(radio(spec.selected, cx));
    }
    if let Some(i) = leading {
        d = d.child(icon(i, Tone::Secondary, cx));
    }
    let mut text = div().flex_1().min_w_0().flex().flex_col().child(div().font_weight(FontWeight::MEDIUM).child(spec.title));
    if let Some(sub) = spec.subtitle {
        text = text.child(caption(sub, cx));
    }
    d = d.child(text);
    if let Some(t) = trailing {
        d = d.child(t);
    }
    d
}

pub fn field_box(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::MD)
        .h(Size::OPTION_COMPACT)
        .px(Space::XL)
        .rounded(Radius::CARD)
        .border_1()
        .border_color(th.line_strong)
        .bg(th.surface)
        .text_color(th.ink)
        .text_size(Type::BASE)
}
