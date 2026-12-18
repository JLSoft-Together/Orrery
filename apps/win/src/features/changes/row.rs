use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::git::GitStageState;
use crate::vm::status::Status;
use gpui::{App, Div, ElementId, SharedString, Stateful, div, prelude::*};

pub(super) fn group_name(ix: usize) -> SharedString {
    SharedString::from(format!("chg-row-{ix}"))
}

pub(super) fn actions_shown(selected: bool) -> bool {
    selected
}

pub(super) fn staged_mark(state: GitStageState) -> Option<(Status, &'static str)> {
    match state {
        GitStageState::Staged => Some((Status::Done, "changes.mark.staged")),
        GitStageState::Partial => Some((Status::Waiting, "changes.mark.partial")),
        GitStageState::Unstaged => None,
    }
}

pub(super) fn line_counts(added: usize, removed: usize) -> Option<(Option<String>, Option<String>)> {
    let add = (added > 0).then(|| format!("+{added}"));
    let del = (removed > 0).then(|| format!("-{removed}"));
    (add.is_some() || del.is_some()).then_some((add, del))
}

pub(super) fn counts_el(ix: usize, added: usize, removed: usize, cx: &App) -> Option<Div> {
    let (add, del) = line_counts(added, removed)?;
    let th = theme(cx);
    let (green, red) = (Tone::Status(Status::Done).color(th), Tone::Status(Status::Error).color(th));
    Some(
        div()
            .debug_selector(move || format!("chg-counts-{ix}"))
            .flex()
            .flex_none()
            .gap(Space::XS)
            .text_size(Type::X2S)
            .children(add.map(|a| div().text_color(green).child(SharedString::from(a))))
            .children(del.map(|d| div().text_color(red).child(SharedString::from(d)))),
    )
}

pub(super) fn mark_el(ix: usize, state: GitStageState, cx: &App) -> Stateful<Div> {
    let slot = div().id(("chg-mark", ix)).flex().flex_none().items_center().justify_center().w(Space::MD);
    match staged_mark(state) {
        Some((status, key)) => {
            let label = crate::ui::i18n::t(cx, key);
            slot.debug_selector(move || format!("chg-staged-{ix}")).aria_label(label.clone()).tooltip(kit::tip(label)).child(kit::dot(Tone::Status(status), cx))
        }
        None => slot,
    }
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
    fn idle_actions_stay_hidden_even_when_the_file_is_staged() {
        assert!(!actions_shown(false));
        assert!(actions_shown(true));
    }

    #[test]
    fn staged_files_get_their_own_mark() {
        assert_eq!(staged_mark(GitStageState::Staged).map(|m| m.0), Some(Status::Done));
        assert_eq!(staged_mark(GitStageState::Partial).map(|m| m.0), Some(Status::Waiting));
        assert_eq!(staged_mark(GitStageState::Unstaged), None);
    }

    #[test]
    fn line_counts_skip_zero_sides_and_vanish_without_data() {
        assert_eq!(line_counts(0, 0), None);
        assert_eq!(line_counts(3, 0), Some((Some("+3".into()), None)));
        assert_eq!(line_counts(0, 2), Some((None, Some("-2".into()))));
        assert_eq!(line_counts(12, 4), Some((Some("+12".into()), Some("-4".into()))));
    }
}
