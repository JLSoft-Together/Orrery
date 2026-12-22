use crate::ui::i18n::t;
use crate::ui::kit;
use crate::ui::theme::theme;
use super::view::RailView;
use crate::vm::channels::{ChannelEvent, install_bus};
use crate::vm::ci_board::{EVENT, apply_event, chip_state, worktree_key};
use crate::vm::worktrees::WorktreeTable;
use gpui::{App, Context, Div, Stateful, Subscription, div, prelude::*};

pub(super) fn chip(cx: &App, table: &WorktreeTable, key: &str) -> Option<Stateful<Div>> {
    let (repo, branch) = worktree_key(key)?;
    let state = chip_state(cx, table, repo, branch)?;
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

pub(super) fn follow(cx: &mut Context<RailView>) -> Subscription {
    let bus = install_bus(cx);
    cx.subscribe(&bus, |_, _, ev: &ChannelEvent, cx| {
        if ev.name == EVENT && apply_event(cx, &ev.payload) {
            cx.notify();
        }
    })
}
