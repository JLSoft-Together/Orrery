use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, SharedString, Stateful, div, prelude::*};

pub(super) fn group_name(ix: usize) -> SharedString {
    SharedString::from(format!("chg-row-{ix}"))
}

pub(super) fn actions_shown(selected: bool, staged: bool) -> bool {
    selected || staged
}

pub(super) fn file_row(id: impl Into<ElementId>, group: SharedString, selected: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.extra.rail_hover;
    let d = div()
        .id(id)
        .group(group)
        .h(Size::LOG_ROW)
        .w_full()
        .flex()
        .items_center()
        .gap(Space::SM)
        .pl(Space::MD)
        .pr(Space::MD)
        .rounded_none()
        .text_size(Type::SM)
        .whitespace_nowrap()
        .overflow_hidden()
        .cursor_pointer();
    if selected { d.bg(th.extra.rail_selected).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}

pub(super) fn reveal_on_hover<E: StatefulInteractiveElement + Styled>(button: E, group: SharedString, shown: bool) -> E {
    if shown {
        return button;
    }
    button.opacity(0.0).group_hover(group, |s| s.opacity(1.0)).focus_visible(|s| s.opacity(1.0))
}

pub(super) fn name_label(path: &str, max_chars: usize, cx: &App) -> Div {
    let th = theme(cx);
    let (name, parent) = kit::split_path(path);
    let room = max_chars.saturating_sub(name.chars().count() + 1);
    let mut d = div().flex().flex_1().min_w_0().items_baseline().gap(Space::SM).overflow_hidden().whitespace_nowrap();
    d = d.child(div().flex_none().text_size(Type::SM).text_color(th.ink).child(SharedString::from(kit::middle_ellipsis(name, max_chars.max(8)))));
    if !parent.is_empty() && room >= 4 {
        d = d.child(div().min_w_0().text_size(Type::X2S).text_color(th.ink_muted).child(SharedString::from(kit::middle_ellipsis(parent, room))));
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_actions_are_hidden_but_selected_or_staged_show() {
        assert!(!actions_shown(false, false));
        assert!(actions_shown(true, false));
        assert!(actions_shown(false, true));
    }
}
