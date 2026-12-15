use super::model::{LaunchBlock, LaunchMachine, NewSession};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, OptionSpec};
use crate::ui::tokens::Space;
use crate::vm::launch::{LaunchAgent, LaunchRequest};
use crate::vm::machines::MachineLink;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum LaunchEvent {
    Create(LaunchRequest),
    Dismiss,
}

pub struct NewSessionView {
    model: NewSession,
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
        NewSessionView { model, focus: cx.focus_handle() }
    }

    pub fn model(&self) -> &NewSession {
        &self.model
    }

    pub fn set_agent(&mut self, agent: LaunchAgent, cx: &mut Context<Self>) {
        self.model.agent = agent;
        cx.notify();
    }

    pub fn select_machine(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.model.select_machine(id) {
            cx.notify();
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        if let Some(r) = self.model.request() {
            cx.emit(LaunchEvent::Create(r));
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(LaunchEvent::Dismiss),
            "enter" => self.create(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn subtitle(m: &LaunchMachine, cx: &App) -> SharedString {
        let n = m.session_count.to_string();
        if let Some(LaunchBlock::Offline) = NewSession::block_for(m) {
            return t(cx, "launch.sub.offline");
        }
        let key = match m.info.link {
            MachineLink::Local => "launch.sub.local",
            MachineLink::Lan => "launch.sub.lan",
            MachineLink::Relay => "launch.sub.relay",
        };
        t_args(cx, key, &[("count", n)])
    }

    fn machine_tag(m: &LaunchMachine, cx: &App) -> SharedString {
        match (NewSession::block_for(m), m.info.role) {
            (Some(LaunchBlock::Offline), _) => t(cx, "reach.offline"),
            (_, Some(r)) => t_args(cx, "inbox.role", &[("role", t(cx, r.key()).to_string())]),
            (_, None) => t(cx, "launch.local"),
        }
    }

    fn machines(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap(Space::SM);
        for m in &self.model.machines {
            let title = if m.info.is_local() { t_args(cx, "pane.local", &[("os", os_name().into())]) } else { SharedString::from(m.info.name.clone()) };
            let spec = OptionSpec { title, subtitle: Some(Self::subtitle(m, cx)), selected: m.info.id == self.model.machine_id, disabled: !m.selectable(), compact: false };
            let id = m.info.id.clone();
            let tag = kit::tag(Self::machine_tag(m, cx), cx).into_any_element();
            col = col.child(
                kit::option_card(SharedString::from(format!("launch-m-{id}")), spec, Some(Icon::Desktop), Some(tag), cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.select_machine(&id, cx))),
            );
        }
        kit::field_group(t(cx, "launch.machine"), col, cx)
    }

    fn projects(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().flex_wrap().gap(Space::SM);
        for p in self.model.projects() {
            let spec = OptionSpec {
                title: SharedString::from(p.name.clone()),
                subtitle: None,
                selected: self.model.project.as_deref() == Some(p.path.as_str()),
                disabled: false,
                compact: true,
            };
            let path = p.path.clone();
            row = row.child(kit::option_card(SharedString::from(format!("launch-p-{path}")), spec, Some(Icon::Folder), None, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.model.select_project(&path);
                cx.notify();
            })));
        }
        if self.model.projects().is_empty() {
            row = row.child(kit::caption(t(cx, "launch.noProject"), cx));
        }
        kit::field_group(t(cx, "launch.project"), row, cx)
    }

    fn agents(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().gap(Space::SM);
        for a in LaunchAgent::ALL {
            let icon = match a {
                LaunchAgent::Claude => Icon::Claude,
                LaunchAgent::Codex => Icon::Codex,
                LaunchAgent::Shell => Icon::Terminal,
            };
            let spec = OptionSpec { title: t(cx, a.key()), subtitle: None, selected: self.model.agent == a, disabled: false, compact: true };
            row = row.child(
                kit::option_card(SharedString::from(format!("launch-a-{}", a.key())), spec, Some(icon), None, cx)
                    .flex_1()
                    .on_click(cx.listener(move |this, _, _, cx| this.set_agent(a, cx))),
            );
        }
        kit::field_group(t(cx, "launch.agent"), row, cx)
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
            .gap(Space::MD)
            .child(kit::button("launch-cancel", None, t(cx, "launch.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(LaunchEvent::Dismiss))))
            .child(
                kit::button("launch-create", None, t(cx, "launch.create"), ButtonKind::Primary, can, cx)
                    .child(kit::kbd("Enter", cx))
                    .on_click(cx.listener(|this, _, _, cx| this.create(cx))),
            );
        let body = div().flex().flex_col().gap(Space::XXL).child(self.machines(cx)).child(self.projects(cx)).child(self.agents(cx));
        let footer = div().flex().flex_1().items_center().justify_between().gap(Space::MD).child(note).child(buttons);
        div()
            .id("new-session")
            .key_context("NewSession")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(kit::dialog(Icon::Plus, t(cx, "launch.title"), body, footer, cx))
    }
}
