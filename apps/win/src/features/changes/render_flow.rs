use super::flow::merge_key;
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, KeyDownEvent, MouseButton, SharedString, div, prelude::*};

impl ChangesView {
    pub(super) fn commit_box(&self, cx: &mut Context<Self>) -> AnyElement {
        let msg = self.commit_input.read(cx).text().to_owned();
        let flow = &self.state.flow;
        let (committing, amending) = (flow.committing, flow.amending());
        let enabled = self.state.can_commit(&msg);
        let label = if amending { t(cx, "changes.commit.amendAction") } else { t_args(cx, "changes.commit", &[("count", self.state.staged_count().to_string())]) };
        let input = if committing {
            kit::body(SharedString::from(msg.clone()), cx).max_h(Size::OPTION * 3.0).overflow_hidden().opacity(0.55).into_any_element()
        } else {
            self.commit_input.clone().into_any_element()
        };
        let ic = if committing { Icon::Working } else { Icon::Commit };
        let mut row = kit::button_row().child(
            kit::button("chg-commit", Some(ic), label, ButtonKind::Primary, enabled, cx).tooltip(kit::tip(t(cx, "changes.commit.hint"))).on_click(cx.listener(|this, _, _, cx| this.commit(cx))),
        );
        if committing {
            row = row.child(
                kit::button("chg-commit-cancel", Some(Icon::Stop), t(cx, "changes.commit.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_commit(cx))),
            );
        } else if let Some(head) = flow.head.as_ref().filter(|_| flow.can_amend()) {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .child(kit::checkbox("chg-amend", flow.amend, true, cx).tooltip(kit::tip(t(cx, "changes.commit.amendHint"))).on_click(cx.listener(|this, _, _, cx| this.toggle_amend(cx))))
                    .child(kit::caption(t(cx, "changes.commit.amend"), cx)),
            );
            if amending {
                row = row.child(kit::caption(t_args(cx, "changes.commit.amendTarget", &[("commit", head.label.clone())]), cx));
            }
        }
        let idle = !committing && !enabled && !msg.trim().is_empty() && self.state.staged_count() == 0 && !self.state.busy;
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(Space::SM)
            .p(Space::MD)
            .child(input)
            .child(row)
            .when(idle, |d| d.child(kit::caption(t(cx, "changes.block.nothing"), cx)))
            .into_any_element()
    }

    pub(super) fn merge_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let kind = self.state.flow.merge.as_deref()?;
        let text = t_args(cx, "changes.merge.open", &[("kind", t(cx, merge_key(kind)).to_string())]);
        let hint = match kind {
            "squash" => "changes.block.noAbort",
            "merge" => "changes.merge.hint",
            _ => "changes.merge.hintTerminal",
        };
        let mut bar = kit::banner(Icon::Branch, Status::Waiting, cx)
            .mx(Space::MD)
            .my(Space::XS)
            .child(div().flex_1().min_w_0().flex().flex_col().child(text).child(kit::caption(t(cx, hint), cx)));
        if kind != "squash" {
            bar = bar.child(
                kit::button("chg-abort", None, t(cx, "changes.merge.abort"), ButtonKind::Secondary, !self.state.busy, cx).on_click(cx.listener(|this, _, _, cx| this.request_abort(cx))),
            );
        }
        Some(bar.into_any_element())
    }

    pub(super) fn empty_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let commit = self.state.shows_commit_box().then(|| div().flex_none().child(kit::rule(cx)).child(self.commit_box(cx)));
        div().size_full().flex().flex_col().child(div().flex_1().min_h_0().child(self.empty_body(cx))).children(self.note_line(cx)).children(commit).into_any_element()
    }

    fn empty_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.open_log.is_some().then(|| {
            kit::button("chg-open-log", Some(Icon::History), t(cx, "changes.openLog"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.open_log_now(cx)))
        });
        let push = self.open_push.is_some().then(|| {
            div().debug_selector(|| "chg-push".into()).child(
                kit::button("chg-push", Some(Icon::Upload), t(cx, "log.branches.push"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.open_push_now(cx))),
            )
        });
        kit::empty_state(Icon::Done, t(cx, "changes.empty.title"), t(cx, "changes.empty.body"), cx).children(push).children(open).into_any_element()
    }

    pub(super) fn stash_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let form = self.state.flow.stash.as_ref()?;
        let input = div()
            .id("chg-stash-input")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "enter" {
                    this.submit_stash(cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.stash_input.clone());
        let mut body = div().flex().flex_col().gap(Space::MD).child(kit::field_group(t(cx, "changes.stash.name"), input, cx));
        if form.has_untracked {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(kit::checkbox("chg-stash-untracked", form.untracked, true, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_stash_untracked(cx))))
                    .child(kit::body(t(cx, "changes.stash.untracked"), cx)),
            );
        }
        body = body.child(kit::caption(t(cx, "changes.stash.hint"), cx));
        let ready = form.guard.is_some() && !self.state.busy;
        let footer = kit::button_row()
            .child(div().flex_1())
            .child(kit::button("chg-stash-cancel", None, t(cx, "changes.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.close_stash(cx))))
            .child(kit::button("chg-stash-ok", None, t(cx, "changes.stash.action"), ButtonKind::Primary, ready, cx).on_click(cx.listener(|this, _, _, cx| this.submit_stash(cx))));
        let dialog = kit::dialog(Icon::Queue, t(cx, "changes.stash.title"), body, footer, cx).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        Some(
            kit::scrim(cx)
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_stash(cx)))
                .child(dialog)
                .into_any_element(),
        )
    }
}
