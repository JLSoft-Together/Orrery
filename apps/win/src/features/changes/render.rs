use super::model::{Confirm, Note, Phase, error_key};
use super::sections::list_rows;
use super::view::{ChangesView, CommitStaged, Menu, ToggleChangesSide, ToggleChangesWrap, ToggleDiffOptions};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, SplitSpec, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use crate::vm::tree::project_name;
use gpui::{AnyElement, ClickEvent, Context, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, Render, SharedString, Window, div, list, prelude::*};

impl ChangesView {
    pub(super) fn note_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let note = self.state.note.as_ref().filter(|n| !matches!(n, Note::Hint(_)))?;
        let (text, tone): (SharedString, Tone) = match note {
            Note::Key(k) => (t(cx, k), Tone::Status(Status::Error)),
            Note::Failed(m) => (SharedString::from(m.clone()), Tone::Status(Status::Error)),
            Note::Committed(s) => (t_args(cx, "changes.commit.done", &[("summary", s.clone())]), Tone::Status(Status::Done)),
            Note::Stashed(name) => (t_args(cx, "changes.stash.done", &[("name", name.clone())]), Tone::Status(Status::Done)),
            Note::Sending => (t(cx, "changes.comment.sending"), Tone::Status(Status::Working)),
            Note::Sent(n) => (t_args(cx, "changes.comment.sent", &[("count", n.to_string())]), Tone::Status(Status::Done)),
            Note::Hint(k) => (t(cx, k), Tone::Status(Status::Waiting)),
        };
        Some(
            div()
                .flex()
                .items_start()
                .gap(Space::SM)
                .px(Space::MD)
                .py(Space::XS)
                .child(kit::strong(text, tone, cx).flex_1().min_w_0())
                .child(kit::icon_button("chg-note-x", Icon::Close, cx).on_click(cx.listener(|this, _, _, cx| this.dismiss_note(cx))))
                .into_any_element(),
        )
    }

    fn side_panel_el(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.file_list.sync(list_rows(&self.state.files, self.collapsed));
        let files = list(self.file_list.state.clone(), cx.processor(move |this, rix: usize, _, cx| this.list_item(&rows, rix, cx))).flex_1().min_h_0();
        div().size_full().flex().flex_col().child(files).children(self.note_line(cx)).child(kit::rule(cx)).child(self.commit_box(cx)).into_any_element()
    }

    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.state;
        let side = self.side_panel(cx);
        let compact = self.compact.is_some();
        let summary = if compact {
            t_args(cx, "changes.files", &[("count", s.files.len().to_string())])
        } else {
            t_args(cx, "changes.summary", &[("files", s.files.len().to_string()), ("add", s.added.to_string()), ("del", s.removed.to_string())])
        };
        let branch = SharedString::from(s.current_branch().map(str::to_owned).unwrap_or_else(|| t(cx, "changes.branch.none").to_string()));
        kit::pane_header(cx)
            .when(!compact, |d| {
                d.child(
                    kit::toggle_button("chg-sidebar", Icon::Sidebar, !side.collapsed, cx)
                        .tooltip(kit::tip(t(cx, "changes.toggleSide")))
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_side(cx))),
                )
            })
            .child(kit::icon(Icon::Folder, Tone::Tertiary, cx))
            .child(kit::strong(SharedString::from(project_name(&self.repo)), Tone::Primary, cx).flex_none())
            .child(kit::chip("chg-branch", Some(Icon::Branch), branch, cx).cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.toggle_menu(Menu::Branches, cx))))
            .child(kit::caption(summary, cx).flex_1().min_w_0())
            .when(s.busy, |d| d.child(kit::icon(Icon::Working, Tone::Tertiary, cx)))
            .when(!compact, |d| {
                d.child(self.diff_controls(cx)).child(
                    kit::toggle_button("chg-wrap", Icon::Wrap, self.wrap(cx), cx)
                        .tooltip(kit::tip(t(cx, "code.wrap")))
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_wrap(cx))),
                )
            })
            .when(s.can_stash(), |d| {
                d.child(
                    kit::icon_button("chg-stash", Icon::Queue, cx)
                        .tooltip(kit::tip(t(cx, "changes.stash.title")))
                        .on_click(cx.listener(|this, _, window, cx| this.open_stash(window, cx))),
                )
            })
            .children(self.review_button(cx))
            .children(self.header.clone())
            .child(kit::icon_button("chg-reload", Icon::Refresh, cx).tooltip(kit::tip(t(cx, "changes.reload"))).on_click(cx.listener(|this, _, _, cx| {
                this.probe_codex(cx);
                this.load(cx)
            })))
            .into_any_element()
    }

    fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.clone()?;
        if menu == Menu::Options {
            return Some(self.options_layer(cx));
        }
        let mut pop = kit::popover(cx).absolute().top(Size::PANE_HEAD).right(Space::XL).w(Size::CARD_MAX / 2.0).flex().flex_col().p(Space::XS);
        match menu {
            Menu::Branches => {
                pop = pop.child(kit::menu_section(t(cx, "changes.branch.switch"), cx));
                for (i, b) in self.state.branches.iter().enumerate() {
                    let name = b.name.clone();
                    pop = pop.child(
                        kit::menu_item(("chg-br", i), b.current, cx)
                            .child(kit::icon(if b.current { Icon::Check } else { Icon::Branch }, Tone::Tertiary, cx))
                            .child(kit::truncate(SharedString::from(b.name.clone())))
                            .on_click(cx.listener(move |this, _, _, cx| this.request_switch(&name, cx))),
                    );
                }
            }
            Menu::Options => {}
            Menu::Targets(targets) => {
                pop = pop.child(kit::menu_section(t(cx, "changes.comment.pick"), cx));
                for (i, target) in targets.into_iter().enumerate() {
                    let title = SharedString::from(target.title.clone());
                    pop = pop.child(
                        kit::menu_item(("chg-tg", i), false, cx)
                            .child(kit::icon(Icon::Agent, Tone::Tertiary, cx))
                            .child(kit::truncate(title))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.send_to(&target, cx))),
                    );
                }
            }
        }
        Some(pop.into_any_element())
    }

    fn confirm_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.state.confirm.as_ref()?;
        if let Confirm::Secrets { hits, .. } = c {
            return Some(self.secret_layer(hits.clone(), cx));
        }
        let (title, body, ok): (SharedString, SharedString, &str) = match c {
            Confirm::DiscardFile(f) => (
                t(cx, "changes.confirm.discardFile"),
                SharedString::from([vec![f.change.path.clone(), t(cx, super::flow::discard_reason(f.change.kind)).to_string()], f.preview.clone()].concat().join("\n")),
                "changes.discard",
            ),
            Confirm::DiscardAll(p) => {
                let shown: Vec<String> = p.changes.iter().take(super::flow::PREVIEW_LINES).map(|f| f.path.clone()).collect();
                let more = p.changes.len().saturating_sub(shown.len());
                let tail = if more > 0 { vec![t_args(cx, "changes.confirm.discardAllMore", &[("count", more.to_string())]).to_string()] } else { Vec::new() };
                let key = if p.staged { "changes.confirm.discardStaged" } else { "changes.confirm.discardAll" };
                (t_args(cx, key, &[("count", p.changes.len().to_string())]), SharedString::from([shown, tail].concat().join("\n")), "changes.discardAll")
            }
            Confirm::AbortMerge { kind, guard } => (
                t_args(cx, "changes.merge.abortTitle", &[("kind", t(cx, super::flow::merge_key(kind)).to_string())]),
                t_args(cx, "changes.merge.abortBody", &[("count", guard.as_ref().map_or(0, |g| g.count).to_string())]),
                "changes.merge.abort",
            ),
            Confirm::DiscardHunk { path, preview, .. } => {
                (t(cx, "changes.confirm.discardHunk"), SharedString::from(format!("{path}\n{}", preview.join("\n"))), "changes.discardHunk")
            }
            Confirm::RevertBlock { path, preview, .. } => (t(cx, "diff.confirm.revert"), SharedString::from(format!("{path}\n{}", preview.join("\n"))), "diff.revert"),
            Confirm::SwitchBranch(name) => (t_args(cx, "changes.confirm.switch", &[("name", name.clone())]), t(cx, "changes.confirm.switchBody"), "changes.branch.switchOk"),
            Confirm::Secrets { .. } => return None,
        };
        let body = if crate::vm::share::is_on(cx) { SharedString::from(crate::vm::share::HIDDEN) } else { body };
        let footer = kit::button_row()
            .child(kit::caption(t(cx, "changes.confirm.undoable"), cx).flex_1())
            .child(kit::button("chg-cancel", None, t(cx, "changes.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_pending(cx))))
            .child(kit::button("chg-ok", None, t(cx, ok), ButtonKind::Danger, c.ready() && !self.state.busy, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_pending(cx))));
        let dialog = kit::dialog(Icon::Error, title, kit::code_block(body, cx), footer, cx).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        Some(
            kit::scrim(cx)
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.cancel_pending(cx)))
                .child(dialog)
                .into_any_element(),
        )
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        if self.diff_key(ev, window, cx) {
            cx.stop_propagation();
            return;
        }
        if self.diff_nav_key(ev, window, cx) {
            cx.stop_propagation();
            return;
        }
        if ev.keystroke.key == "f7" {
            self.step_block(if ev.keystroke.modifiers.shift { -1 } else { 1 }, cx);
            cx.stop_propagation();
            return;
        }
        if ev.keystroke.key == "escape" {
            if self.close_ctx() {
                cx.notify();
            } else if self.state.flow.stash.is_some() {
                self.close_stash(cx);
            } else if self.state.confirm.is_some() {
                self.cancel_pending(cx);
            } else if self.menu.take().is_some() || self.state.sel.is_some() {
                self.clear_selection(cx);
            }
        }
    }
}

impl Render for ChangesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle_wanted(window, cx);
        let body: AnyElement = match &self.state.phase {
            Phase::Loading => kit::shimmer(6, cx).p(Space::XL).into_any_element(),
            Phase::Empty if self.state.flow.merge.as_deref() != Some("merge") => self.empty_panel(cx),
            Phase::Failed(e) => kit::empty_state(Icon::Error, t(cx, "changes.err.title"), t(cx, error_key(e)), cx).into_any_element(),
            Phase::Ready | Phase::Empty if self.compact.is_some() => self.side_panel_el(cx),
            Phase::Ready | Phase::Empty => {
                let side = self.side_panel(cx);
                let spec = SplitSpec { id: "chg-split", width: side.width, collapsed: side.collapsed };
                let (list, diff) = (self.side_panel_el(cx), self.diff_panel(cx));
                kit::resizable_split(spec, list, diff, cx, |this: &mut ChangesView, w, cx| this.set_side_width(w, cx)).into_any_element()
            }
        };
        let (menu, confirm, ctx) = (self.menu_layer(cx), self.confirm_layer(cx), self.ctx_layer(cx));
        let (merge, stash) = (self.merge_banner(cx), self.stash_layer(cx));
        div()
            .id("changes")
            .debug_selector({
                let compact = self.compact.is_some();
                move || if compact { "changes-compact".into() } else { "changes".into() }
            })
            .key_context("Changes")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.close_ctx() {
                        cx.notify()
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.text_track(ev, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.finish_drag(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.finish_drag(cx)))
            .on_action(cx.listener(|this, _: &ToggleChangesSide, _, cx| this.toggle_side(cx)))
            .on_action(cx.listener(|this, _: &ToggleChangesWrap, _, cx| this.toggle_wrap(cx)))
            .on_action(cx.listener(|this, _: &CommitStaged, _, cx| this.commit(cx)))
            .on_action(cx.listener(|this, _: &ToggleDiffOptions, _, cx| this.toggle_options(cx)))
            .child(self.header(cx))
            .children(merge)
            .child(div().flex_1().min_h_0().child(body))
            .children(menu)
            .children(ctx)
            .children(confirm)
            .children(stash)
    }
}
