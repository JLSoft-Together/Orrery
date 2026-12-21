use super::root::{Overlay, Root};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::status::Status;
use crate::vm::tree::{session_status, session_title};
use gpui::{AnyElement, Context, IntoElement, MouseButton, SharedString, Window, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmClose {
    pub session: String,
    pub title: String,
    pub live: bool,
    pub ended: bool,
    pub more: Vec<String>,
    pub busy: Vec<String>,
}

pub fn render(c: &ConfirmClose, focus: gpui::FocusHandle, cx: &mut Context<Root>) -> AnyElement {
    let body_key = match (c.ended, c.live) {
        (true, _) => "rail.close.bodyEnded",
        (false, true) => "rail.close.bodyLive",
        (false, false) => "rail.close.body",
    };
    let many = c.more.len() + 1;
    let ok_key = if c.ended { "rail.close.dismiss" } else { "rail.close.ok" };
    let ok_label = if many > 1 && !c.ended { t_args(cx, "close.okMany", &[("count", many.to_string())]) } else { t(cx, ok_key) };
    let footer = kit::button_row()
        .child(kit::caption(t(cx, body_key), cx).flex_1())
        .child(
            kit::button("close-cancel", None, t(cx, "rail.close.cancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
        )
        .child(kit::button("close-ok", None, ok_label, ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, window, cx| this.confirm_close(window, cx))));
    let title = t_args(cx, "rail.close.title", &[("title", crate::vm::share::name(cx, &c.title))]);
    let ids = if c.busy.is_empty() { std::iter::once(c.session.as_str()).chain(c.more.iter().map(String::as_str)).collect::<Vec<_>>().join(", ") } else { c.busy.join("\n") };
    let ids = crate::vm::share::name(cx, &ids);
    kit::dialog(Icon::Close, title, kit::code_block(SharedString::from(ids), cx), footer, cx)
        .id("confirm-close")
        .key_context("ConfirmClose")
        .track_focus(&focus)
        .capture_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
            if ev.keystroke.key == "escape" {
                this.close_overlay(window, cx);
                cx.stop_propagation();
            }
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).into_any_element()
}

impl Root {
    pub fn request_close(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let Some(term) = vm.state_of(id).and_then(|(_, s)| s.terminal(id)) else { return };
        let ended = term.ended_at.is_some();
        let open = self.workspace.read(cx).has_session(id);
        if !ended && !open {
            return;
        }
        let live = matches!(session_status(term), Status::Working | Status::Waiting);
        self.overlay = Some(Overlay::Confirm(ConfirmClose { session: id.to_owned(), title: session_title(term), live, ended, more: Vec::new(), busy: if live { vec![session_title(term)] } else { Vec::new() } }));
        window.focus(&self.confirm_focus, cx);
        cx.notify();
    }

    pub fn request_close_many(&mut self, ids: &[String], window: &mut Window, cx: &mut Context<Self>) {
        let ws = self.workspace.read(cx);
        let vm = self.vm.read(cx);
        let picked: Vec<String> = ids
            .iter()
            .filter(|id| {
                let Some(term) = vm.state_of(id).and_then(|(_, s)| s.terminal(id)) else { return false };
                term.ended_at.is_some() || ws.has_session(id)
            })
            .cloned()
            .collect();
        let busy: Vec<String> = picked
            .iter()
            .filter_map(|id| vm.state_of(id).and_then(|(_, s)| s.terminal(id)))
            .filter(|t| matches!(session_status(t), Status::Working | Status::Waiting))
            .map(session_title)
            .collect();
        let live = !busy.is_empty();
        match picked.as_slice() {
            [] => {}
            [one] => self.request_close(&one.clone(), window, cx),
            [first, rest @ ..] => {
                let title = t_args(cx, "rail.bulk.count", &[("count", picked.len().to_string())]).to_string();
                self.overlay = Some(Overlay::Confirm(ConfirmClose { session: first.clone(), title, live, ended: false, more: rest.to_vec(), busy }));
                window.focus(&self.confirm_focus, cx);
                cx.notify();
            }
        }
    }

    pub fn confirm_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::Confirm(c)) = self.overlay.take() else { return };
        for id in std::iter::once(&c.session).chain(c.more.iter()) {
            self.workspace.update(cx, |w, cx| w.close_session(id, window, cx));
            let ended = self.vm.read(cx).state.terminal(id).is_some_and(|t| t.ended_at.is_some());
            if ended {
                self.vm.update(cx, |m, cx| m.dismiss(id, cx));
            }
        }
        self.close_overlay(window, cx);
    }

    pub fn confirm_pending(&self) -> Option<&ConfirmClose> {
        match &self.overlay {
            Some(Overlay::Confirm(c)) => Some(c),
            _ => None,
        }
    }
}
