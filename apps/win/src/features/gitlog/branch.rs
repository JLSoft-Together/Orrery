use super::ops::{Op, error_text};
use super::push_model::problem_key;
use super::render_ops::tabbed;
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize, InputEvent, TextInput};
use crate::ui::tokens::Space;
use crate::vm::git_remote::{self, Access, OpError};
use core_vm::git_refs::check_branch_name;
use gpui::{AnyElement, AppContext, Context, Entity, FocusHandle, Focusable, KeyDownEvent, SharedString, Subscription, Window, div, prelude::*};
use serde_json::json;

pub struct BranchForm {
    pub base: String,
    pub base_label: String,
    pub name: String,
    pub checkout: bool,
    pub touched: bool,
    pub failure: Option<OpError>,
    input: Entity<TextInput>,
    focus: FocusHandle,
    stops: Vec<FocusHandle>,
    _sub: Subscription,
}

impl BranchForm {
    pub fn ready(&self) -> bool {
        check_branch_name(Some(&self.name)).is_ok()
    }
}

impl LogView {
    pub fn branch_form(&self) -> Option<&BranchForm> {
        self.ops.branch.as_ref()
    }

    pub fn open_new_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.allowed().create {
            return;
        }
        let (base, base_label) = match (self.picked(), self.state.selected.clone()) {
            (Some(p), _) => (p.reference, p.name),
            (None, Some(hash)) => (hash.clone(), super::model::short_hash(&hash)),
            _ => ("HEAD".to_owned(), "HEAD".to_owned()),
        };
        self.ops.remember_focus(window, cx);
        self.ops.notice = None;
        let input = cx.new(|cx| TextInput::new(SharedString::default(), Some(Icon::Branch), cx).named("log-branch-name"));
        let sub = cx.subscribe(&input, |this: &mut LogView, input, ev: &InputEvent, cx| {
            let InputEvent::Changed(q) = ev;
            let Some(f) = this.ops.branch.as_mut() else { return };
            f.name = q.clone();
            f.touched = true;
            f.failure = None;
            let bad = !f.ready();
            input.update(cx, |i, cx| i.set_invalid(bad, cx));
            cx.notify();
        });
        let name = input.read(cx).focus_handle(cx);
        let stops = vec![name.clone(), cx.focus_handle(), cx.focus_handle(), cx.focus_handle()];
        self.ops.branch = Some(BranchForm { base, base_label, name: String::new(), checkout: true, touched: false, failure: None, input, focus: cx.focus_handle(), stops, _sub: sub });
        window.focus(&name, cx);
        cx.notify();
    }

    pub fn close_new_branch(&mut self, cx: &mut Context<Self>) {
        if self.ops.busy != Some(Op::Create) && self.ops.branch.take().is_some() {
            self.ops.give_focus_back();
            cx.notify();
        }
    }

    pub fn toggle_checkout(&mut self, cx: &mut Context<Self>) {
        if let Some(f) = self.ops.branch.as_mut().filter(|_| self.ops.busy.is_none()) {
            f.checkout = !f.checkout;
            cx.notify();
        }
    }

    pub fn create_branch(&mut self, cx: &mut Context<Self>) {
        let (Some(root), Some(f)) = (self.state.root.clone(), self.ops.branch.as_mut()) else { return };
        f.touched = true;
        if !f.ready() || self.ops.busy.is_some() {
            cx.notify();
            return;
        }
        f.failure = None;
        let (name, checkout) = (f.name.clone(), f.checkout);
        let args = vec![json!({ "root": root, "name": name, "base": f.base, "checkout": checkout })];
        f.input.update(cx, |i, cx| i.set_disabled(true, cx));
        self.ops.busy = Some(Op::Create);
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, git_remote::BRANCH_CREATE, args, Access::Ask, move |v: &mut LogView, reply, cx| {
            v.ops.busy = None;
            match git_remote::op_result(reply) {
                Ok(()) => {
                    v.close_new_branch(cx);
                    v.report(Ok(()), if checkout { "log.branches.done.switched" } else { "log.branches.done.created" }, &name, cx);
                }
                Err(e) => {
                    if let Some(f) = v.ops.branch.as_mut() {
                        f.failure = Some(e);
                        f.input.update(cx, |i, cx| i.set_disabled(false, cx));
                    }
                    v.after_write(cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    pub(super) fn branch_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.ops.branch.as_ref()?;
        let busy = self.ops.busy == Some(Op::Create);
        let problem = check_branch_name(Some(&f.name)).err().filter(|_| f.touched).map(|p| t(cx, problem_key(p)));
        let message = f.failure.as_ref().map(|e| error_text(e, &f.name, cx)).or(problem);
        let field = kit::field_box(cx).id("log-branch-field").child(f.input.clone()).on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "enter" && !ev.is_held {
                cx.stop_propagation();
                this.create_branch(cx);
            }
        }));
        let body = div()
            .flex()
            .flex_col()
            .gap(Space::MD)
            .child(kit::caption(t_args(cx, "log.branches.from", &[("base", f.base_label.clone())]), cx))
            .child(kit::field_group(t(cx, "log.branches.nameLabel"), field, cx))
            .children(message.map(|m| super::render_ops::error_line(m, cx)))
            .child(super::render_ops::check_line("log-branch-checkout", f.checkout, busy, t(cx, "log.branches.checkout"), &f.stops[1], cx, |v, cx| v.toggle_checkout(cx)));
        let (view, no, yes) = (cx.entity(), cx.entity(), cx.entity());
        let label = t(cx, if busy { "log.branches.creating" } else { "log.branches.create" });
        let footer = kit::button_row()
            .child(Button::new("log-branch-cancel", t(cx, "log.branches.cancel")).focus(f.stops[2].clone()).disabled(busy).on_click(move |_, cx| no.update(cx, |v, cx| v.close_new_branch(cx))))
            .child(
                Button::new("log-branch-create", label)
                    .kind(ButtonKind::Primary)
                    .focus(f.stops[3].clone())
                    .disabled(!f.ready())
                    .loading(busy)
                    .on_click(move |_, cx| yes.update(cx, |v, cx| v.create_branch(cx))),
            );
        let dialog = Dialog::new("log-branch", Icon::Branch, t(cx, "log.branches.newTitle"), tabbed(body, &f.stops), super::render_ops::no_repeat(tabbed(footer, &f.stops)))
            .size(DialogSize::Sm)
            .focus(f.focus.clone(), f.stops.clone())
            .busy(busy)
            .on_close(move |_, cx| view.update(cx, |v, cx| v.close_new_branch(cx)));
        Some(dialog.into_any_element())
    }
}
