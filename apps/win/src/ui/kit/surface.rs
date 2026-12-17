use super::text::{Tone, caption, heading, icon_lg};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::{Button, Chat, Field, Menu, Tip};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::status::Status;
use crate::ui::chrome::{hairline, layer_shadow, level_shadow, ring};
use gpui::{App, BoxShadow, Div, ElementId, FontWeight, Hsla, Pixels, SharedString, Stateful, div, point, prelude::*, relative};
use ui_base::theme::elevation::Level;
use ui_base::theme::extra::{self, Layer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    Hairline,
    Raised,
    Floating,
}

pub fn native_look(th: &Theme) -> bool {
    let (src, scheme) = th.id.source();
    extra::native(src, scheme).is_some()
}

pub fn own_radius(native: Pixels, other: Corner, cx: &App) -> Pixels {
    if native_look(theme(cx)) { native } else { shape::radius(other, cx) }
}

pub fn control_shadow(th: &Theme) -> Vec<BoxShadow> {
    if native_look(th) { layer_shadow(th, Layer::Control) } else { Vec::new() }
}

pub fn field_fill(th: &Theme) -> Hsla {
    if native_look(th) && th.is_dark() { th.line_strong.opacity(Field::FILL_DARK) } else { th.surface }
}

pub fn focus_ring(th: &Theme) -> Vec<BoxShadow> {
    focus_ring_in(th.focus)
}

pub fn focus_ring_in(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow { color: color.opacity(Button::RING_ALPHA), offset: point(Size::NONE, Size::NONE), blur_radius: Size::NONE, spread_radius: Button::RING, inset: false }]
}

pub fn shadow(e: Elevation, cx: &App) -> Vec<BoxShadow> {
    level_shadow(&theme(cx).elev, level_of(e))
}

pub fn level_of(e: Elevation) -> Level {
    match e {
        Elevation::Hairline => Level::Hairline,
        Elevation::Raised => Level::Raised,
        Elevation::Floating => Level::Floating,
    }
}

pub fn panel(e: Elevation, cx: &App) -> Div {
    let th = theme(cx);
    let (bg, radius) = match e {
        Elevation::Hairline => (th.surface, shape::radius(Corner::Card, cx)),
        Elevation::Raised => (th.raised, shape::radius(Corner::Card, cx)),
        Elevation::Floating => (th.control, shape::radius(Corner::Card, cx)),
    };
    let (w, color) = ring(th, level_of(e)).unwrap_or((Size::HAIRLINE, hairline(th)));
    div().rounded(radius).border(w).border_color(color).bg(bg).shadow(shadow(e, cx))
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
    let th = theme(cx);
    let base = if native_look(th) { div().border_1().border_color(th.extra.menu_line).shadow(layer_shadow(th, Layer::Menu)) } else { panel(Elevation::Floating, cx) };
    base.bg(th.raised).text_color(th.ink).rounded(shape::radius(Corner::Menu, cx)).p(Menu::PAD).flex().flex_col()
}

pub fn menu_item(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, pressed) = (th.extra.menu_hover, th.fill_strong);
    let picked = if native_look(th) { hover } else { pressed };
    div()
        .id(id)
        .flex_none()
        .min_h(Menu::ROW_H)
        .py(Space::XXS)
        .w_full()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Menu::ROW_PAD_X)
        .rounded(own_radius(Menu::ROW_RADIUS, Corner::Control, cx))
        .text_size(Menu::ROW_TEXT)
        .line_height(Menu::ROW_LINE)
        .text_color(th.ink)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer()
        .tooltip_show_delay(Tip::DELAY)
        .map(|d| if selected { d.bg(picked) } else { d.hover(move |s| s.bg(hover)) })
        .active(move |s| s.bg(pressed))
}

pub fn menu_item_danger(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let tint = th.error.opacity(if th.is_dark() { 0.2 } else { 0.1 });
    menu_item(id, true, cx).bg(if selected { tint } else { gpui::transparent_black() }).text_color(th.extra.menu_danger).hover(move |s| s.bg(tint))
}

pub fn menu_rule(cx: &App) -> Div {
    div().h(Size::HAIRLINE).flex_none().mx(-Menu::RULE_INSET).my(Menu::RULE_INSET).bg(theme(cx).extra.menu_rule)
}

pub fn banner(ic: Icon, status: Status, cx: &App) -> Div {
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
    shape::label(&label, cx).flex_none().text_size(Menu::LABEL_TEXT).line_height(Type::X2S_LINE).font_weight(FontWeight::SEMIBOLD).text_color(th.ink_muted).px(Menu::ROW_PAD_X).pt(Space::XS).pb(Space::XXS)
}

pub fn empty_ring(ic: Icon, error: bool, cx: &App) -> Div {
    let th = theme(cx);
    let (bg, tone) = if error { (th.error.opacity(0.1), Tone::Status(Status::Error)) } else { (th.extra.accent_fill, Tone::Primary) };
    div().size(Chat::EMPTY_RING).flex_none().flex().items_center().justify_center().rounded_full().bg(bg).child(icon_lg(ic, tone, cx).size(Chat::EMPTY_ICON))
}

pub fn empty_frame() -> Div {
    div().size_full().flex().flex_col().items_center().justify_center().gap(Chat::EMPTY_GAP).p(Space::X4L)
}

pub fn empty_note(body: SharedString, cx: &App) -> Div {
    caption(body, cx).max_w(Chat::EMPTY_TEXT_MAX).text_center().line_height(Type::SM_LINE).text_color(theme(cx).ink_muted)
}

pub fn empty_state(ic: Icon, title: SharedString, body: SharedString, cx: &App) -> Div {
    let d = empty_frame().child(empty_ring(ic, ic == Icon::Error, cx).debug_selector(|| "kit.empty.free.ring".into())).child(heading(title, cx).text_center());
    if body.is_empty() { d } else { d.child(empty_note(body, cx)) }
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
