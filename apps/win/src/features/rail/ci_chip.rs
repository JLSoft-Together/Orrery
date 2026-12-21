use crate::ui::i18n::t;
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::vm::ci_board::{state_of, worktree_key};
use gpui::{App, Div, Stateful, div, prelude::*};

pub(super) fn chip(cx: &App, key: &str) -> Option<Stateful<Div>> {
    let (repo, branch) = worktree_key(key)?;
    let state = state_of(cx, repo, branch)?;
    let ink = state.status().color(theme(cx));
    Some(
        div()
            .id("w8-rail-ci")
            .debug_selector(|| "w8-rail-ci".to_owned())
            .flex()
            .flex_none()
            .items_center()
            .gap(crate::ui::tokens::Space::XS)
            .text_color(ink)
            .child(kit::status_icon(state.status(), cx))
            .child(kit::caption(t(cx, state.short_key()), cx).text_color(ink))
            .tooltip(kit::tip(t(cx, state.key()))),
    )
}
