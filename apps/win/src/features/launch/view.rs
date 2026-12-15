use super::model::{NewSession, WorktreeMode};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextInput};
use crate::ui::tokens::Space;
use crate::vm::launch::{LaunchAgent, LaunchRequest};
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, Subscription, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum LaunchEvent {
    Create(LaunchRequest),
    Dismiss,
}

pub struct NewSessionView {
    pub(super) model: NewSession,
    pub(super) branch: Option<(Entity<TextInput>, Subscription)>,
    focus: FocusHandle,
}

impl EventEmitter<LaunchEvent> for NewSessionView {}

impl Focusable for NewSessionView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl NewSessionView {
    pub fn new(model: NewSession, cx: &mut Context<Self>) -> NewSessionView {
        NewSessionView { model, branch: None, focus: cx.focus_handle() }
    }

    pub fn model(&self) -> &NewSession {
        &self.model
    }

    pub fn set_agent(&mut self, agent: LaunchAgent, cx: &mut Context<Self>) {
        self.model.set_agent(agent);
        cx.notify();
    }

    pub fn set_model(&mut self, model: &str, cx: &mut Context<Self>) {
        self.model.set_model(model);
        cx.notify();
    }

    pub fn select_machine(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.model.select_machine(id) {
            cx.notify();
        }
    }

    pub fn set_mode(&mut self, mode: WorktreeMode, window: &mut Window, cx: &mut Context<Self>) {
        self.model.set_mode(mode);
        if mode == WorktreeMode::New {
            let input = self.branch_input(cx);
            let h = input.focus_handle(cx);
            window.focus(&h, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    pub fn set_branch(&mut self, branch: &str, cx: &mut Context<Self>) {
        let input = self.branch_input(cx);
        input.update(cx, |i, cx| i.set_text(branch, cx));
    }

    pub(super) fn branch_input(&mut self, cx: &mut Context<Self>) -> Entity<TextInput> {
        if let Some((i, _)) = &self.branch {
            return i.clone();
        }
        let input = cx.new(|cx| TextInput::new(t(cx, "launch.wt.branchHint"), Some(Icon::Branch), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(v) => {
                this.model.set_branch(v);
                cx.notify();
            }
        });
        self.branch = Some((input.clone(), sub));
        input
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        if let Some(r) = self.model.request() {
            cx.emit(LaunchEvent::Create(r));
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        match ks.key.as_str() {
            "escape" => cx.emit(LaunchEvent::Dismiss),
            "enter" => self.create(cx),
            "m" if ks.modifiers.alt => {
                self.model.cycle_model();
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for NewSessionView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can = self.model.request().is_some();
        let note = match self.model.block() {
            Some(b) => kit::status_label(crate::vm::status::Status::Stale, t(cx, b.key()), cx),
            None => div().child(t(cx, "launch.hint")),
        };
        let buttons = div()
            .flex()
            .flex_none()
            .gap(Space::MD)
            .child(kit::button("launch-cancel", None, t(cx, "launch.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(LaunchEvent::Dismiss))))
            .child(
                kit::button("launch-create", None, t(cx, "launch.create"), ButtonKind::Primary, can, cx)
                    .child(kit::kbd("Enter", cx))
                    .on_click(cx.listener(|this, _, _, cx| this.create(cx))),
            );
        let body = div()
            .flex()
            .flex_col()
            .gap(Space::XXL)
            .child(self.machines(cx))
            .child(self.projects(cx))
            .child(self.worktree(cx))
            .child(div().flex().gap(Space::XL).child(self.agents(cx)).child(self.models(cx)));
        let footer = div().flex().flex_1().items_center().justify_between().gap(Space::MD).child(div().min_w_0().child(note)).child(buttons);
        div()
            .id("new-session")
            .key_context("NewSession")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(kit::dialog(Icon::Plus, t(cx, "launch.title"), body, footer, cx))
    }
}
