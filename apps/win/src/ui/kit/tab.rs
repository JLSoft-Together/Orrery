use super::surface::chrome_bar;
use super::text::truncate;
use crate::ui::chrome::pane_of;
use crate::ui::shape;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Tabs;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, Hsla, SharedString, Stateful, div, prelude::*};

const TAB_GROUP: &str = "orrery-tab";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabLook {
    pub active: bool,
    pub group_focused: bool,
    pub divider_after: bool,
}

impl From<bool> for TabLook {
    fn from(active: bool) -> TabLook {
        TabLook { active, group_focused: true, divider_after: false }
    }
}

impl From<(bool, bool, bool)> for TabLook {
    fn from((active, group_focused, divider_after): (bool, bool, bool)) -> TabLook {
        TabLook { active, group_focused, divider_after }
    }
}

pub fn divider_between(active: usize, len: usize, i: usize) -> bool {
    i + 1 < len && i != active && i + 1 != active
}

pub fn tab_strip(cx: &App) -> Div {
    let th = theme(cx);
    chrome_bar(Tabs::STRIP_H, cx).bg(th.extra.app_canvas).gap(Tabs::STRIP_GAP).px(Tabs::STRIP_PAD).border_b_1().border_color(th.line)
}

pub fn tab(id: impl Into<ElementId>, lead: impl IntoElement, label: impl Into<SharedString>, look: impl Into<TabLook>, close: Stateful<Div>, cx: &App) -> Stateful<Div> {
    let look = look.into();
    let id = id.into();
    let divider_name = format!("{id}.divider");
    let th = theme(cx);
    let hover = th.extra.tab_hover;
    let close = close.flex_none().size(Tabs::CLOSE).rounded(Tabs::CLOSE_RADIUS);
    let close = if look.active { close } else { close.invisible().group_hover(TAB_GROUP, |s| s.visible()) };
    let d = div()
        .id(id)
        .group(TAB_GROUP)
        .relative()
        .h(shape::tab_h(cx))
        .min_w(Tabs::MIN)
        .max_w(Tabs::MAX)
        .flex()
        .items_center()
        .gap(Space::SM)
        .px(Tabs::PAD_X)
        .rounded(Tabs::RADIUS)
        .text_size(Tabs::TEXT)
        .line_height(Tabs::LINE)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(lead)
        .child(truncate(label))
        .child(close);
    let d = match (look.active, look.group_focused) {
        (true, true) => d.bg(pane_of(cx).colors.tab_active).text_color(th.ink),
        (true, false) => d.bg(th.extra.tab_active_unfocused).text_color(th.ink.opacity(Tabs::UNFOCUSED_TEXT)),
        (false, _) => d.text_color(th.ink_muted).hover(move |s| s.bg(hover)),
    };
    if look.divider_after { d.child(tab_divider(th.extra.tab_divider, divider_name)) } else { d }
}

fn tab_divider(color: Hsla, name: String) -> Div {
    let off = -(Tabs::STRIP_GAP / 2.0 + Size::HAIRLINE / 2.0);
    div().debug_selector(move || name).absolute().top(Tabs::DIVIDER_INSET).bottom(Tabs::DIVIDER_INSET).right(off).w(Size::HAIRLINE).bg(color).group_hover(TAB_GROUP, |s| s.invisible())
}

pub fn pane_header(cx: &App) -> Div {
    let th = theme(cx);
    div().h(shape::pane_head_h(cx)).flex_none().flex().items_center().gap(Space::MD).px(Space::LG).border_b_1().border_color(th.line).text_size(Type::SM).text_color(th.ink_muted)
}

pub fn crumb_sep(cx: &App) -> Div {
    div().text_color(theme(cx).ink_faint).child("/")
}

#[cfg(test)]
mod tests {
    use super::{TabLook, divider_between};

    #[test]
    fn dividers_only_sit_between_two_unselected_tabs() {
        let got: Vec<bool> = (0..5).map(|i| divider_between(2, 5, i)).collect();
        assert_eq!(got, vec![true, false, false, true, false]);
        assert!(!divider_between(0, 1, 0));
        assert_eq!((0..3).map(|i| divider_between(0, 3, i)).collect::<Vec<_>>(), vec![false, true, false]);
    }

    #[test]
    fn a_bare_bool_is_a_focused_tab_without_divider() {
        assert_eq!(TabLook::from(true), TabLook { active: true, group_focused: true, divider_after: false });
        assert_eq!(TabLook::from((false, false, true)), TabLook { active: false, group_focused: false, divider_after: true });
    }
}
