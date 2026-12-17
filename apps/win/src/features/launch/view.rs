use super::extras::parse_accounts;
use super::model::{NewSession, WorktreeMode};
use super::quick::{NavKey, QuickAction};
use super::template_form::FormState;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextInput};
use crate::ui::tokens::Space;
use crate::vm::git::{GitError, GitSource};
use crate::vm::launch::{LaunchAgent, LaunchRequest, WorktreeChoice};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum LaunchEvent {
    Create(Box<LaunchRequest>),
    Templates(Vec<core_vm::workspace::templates::LaunchTemplate>),
    Quick(QuickAction),
    Dismiss,
}

pub struct NewSessionView {
    pub(super) model: NewSession,
    pub(super) branch: Option<(Entity<TextInput>, Subscription)>,
    git: Arc<dyn GitSource>,
    creating: bool,
    pub(super) checking: bool,
    pub(super) error: Option<SharedString>,
    pub(super) focus: FocusHandle,
    pub(super) form: Option<FormState>,
    pub(super) sel: Option<NavKey>,
    pub(super) more: bool,
    pub(super) browsing: bool,
}

fn git_error(e: &GitError, cx: &App) -> SharedString {
    match e {
        GitError::Rejected(s) => SharedString::from(s.clone()),
        GitError::InvalidName => t(cx, "launch.block.branch"),
        _ => t(cx, "launch.wt.failed"),
    }
}

impl EventEmitter<LaunchEvent> for NewSessionView {}

impl Focusable for NewSessionView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl NewSessionView {
    pub fn new(model: NewSession, git: Arc<dyn GitSource>, cx: &mut Context<Self>) -> NewSessionView {
        crate::vm::channels::request(cx, "ccm:accounts-list", Vec::new(), |this: &mut NewSessionView, r, cx| {
            if let Ok(v) = r {
                let (accounts, picks) = parse_accounts(&v);
                this.model.set_accounts(accounts, picks);
                cx.notify();
            }
        });
        NewSessionView { model, branch: None, git, creating: false, checking: false, error: None, focus: cx.focus_handle(), form: None, sel: None, more: false, browsing: false }
    }

    pub fn creating(&self) -> bool {
        self.creating
    }

    pub(super) fn busy(&self) -> bool {
        self.creating || self.checking
    }

    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    pub fn model(&self) -> &NewSession {
        &self.model
    }

    pub fn set_agent(&mut self, agent: LaunchAgent, cx: &mut Context<Self>) {
        self.model.set_agent(agent);
        self.sel = None;
        cx.notify();
    }

    pub(super) fn pick_project(&mut self, path: &str, cx: &mut Context<Self>) {
        self.model.select_project(path);
        self.sel = None;
        self.more = false;
        cx.notify();
    }

    pub fn set_account(&mut self, id: &str, cx: &mut Context<Self>) {
        self.model.set_account(id);
        cx.notify();
    }

    pub fn toggle_template(&mut self, id: &str, cx: &mut Context<Self>) {
        self.model.toggle_template(id);
        cx.notify();
    }

    pub fn set_model(&mut self, model: &str, cx: &mut Context<Self>) {
        self.model.set_model(model);
        cx.notify();
    }

    pub fn select_machine(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.model.select_machine(id) {
            self.sel = None;
            self.more = false;
            cx.notify();
        }
    }

    pub fn set_mode(&mut self, mode: WorktreeMode, window: &mut Window, cx: &mut Context<Self>) {
        self.model.set_mode(mode);
        self.sel = None;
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
                this.error = None;
                this.sel = None;
                cx.notify();
            }
        });
        self.branch = Some((input.clone(), sub));
        input
    }

    pub fn create(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let Some(r) = self.model.request() else { return };
        let WorktreeChoice::New(branch) = r.worktree.clone() else {
            cx.emit(LaunchEvent::Create(Box::new(r)));
            return;
        };
        let (Some(path), Some(repo)) = (self.model.new_worktree_path(), r.cwd.clone()) else { return };
        self.creating = true;
        self.error = None;
        cx.notify();
        let (git, p) = (self.git.clone(), path.clone());
        let task = cx.background_spawn(async move { git.add_worktree(&repo, &p, &branch) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.creating = false;
                match result {
                    Ok(()) => cx.emit(LaunchEvent::Create(Box::new(LaunchRequest { cwd: Some(path.clone()), worktree: WorktreeChoice::Existing(path), ..r }))),
                    Err(e) => v.error = Some(git_error(&e, cx)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.is_some() {
            self.form_key(ev, window, cx);
            return;
        }
        let ks = &ev.keystroke;
        match ks.key.as_str() {
            "escape" => cx.emit(LaunchEvent::Dismiss),
            "enter" => {
                let own = self.focus.is_focused(window);
                if !(own && self.run_selected(cx)) {
                    self.sel = None;
                    self.create(cx);
                }
            }
            "up" | "down" => {
                if !self.focus.is_focused(window) {
                    self.sel = None;
                    cx.notify();
                    return;
                }
                self.move_sel(ks.key == "up", cx);
            }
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vp = window.viewport_size();
        if let (Some(body), Some(footer)) = (self.form_body(cx), self.form_footer(cx)) {
            return self.shell(kit::dialog_sized(kit::DialogSize::Xl, Icon::Edit, t(cx, "tpl.title"), body, footer, cx), vp, cx);
        }
        let can = self.model.request().is_some() && !self.busy();
        let note = match (self.model.block(), &self.error) {
            (_, Some(e)) => kit::status_label(crate::vm::status::Status::Error, e.clone(), cx),
            (Some(b), None) => kit::status_label(crate::vm::status::Status::Stale, t(cx, b.key()), cx),
            (None, None) if self.creating => div().child(t(cx, "launch.wt.creating")),
            (None, None) => div().child(t(cx, "launch.hint")),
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
            .children(self.recent_row(cx))
            .child(self.worktree(cx))
            .child(div().flex().gap(Space::XL).child(self.agents(cx)).child(self.models(cx)))
            .children(self.templates_row(cx))
            .children(self.accounts_row(cx))
            .children(self.resume_section(cx))
            .child(self.quick_section(cx))
            .children(self.soon_note(cx));
        let footer = div().flex().flex_1().items_center().justify_between().gap(Space::MD).child(div().min_w_0().child(note)).child(buttons);
        self.shell(kit::dialog_sized(kit::DialogSize::Xl, Icon::Plus, t(cx, "launch.title"), body, footer, cx), vp, cx)
    }
}

impl NewSessionView {
    fn shell(&self, dialog: gpui::Div, vp: gpui::Size<gpui::Pixels>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("new-session")
            .key_context("NewSession")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(crate::ui::tokens::parts::Dialog::W_XL / 0.96)
            .max_w(gpui::relative(1.0))
            .flex()
            .justify_center()
            .child(dialog.max_h(vp.height * 0.92))
    }
}
