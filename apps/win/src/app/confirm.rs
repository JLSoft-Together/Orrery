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
}

pub fn render(c: &ConfirmClose, cx: &mut Context<Root>) -> AnyElement {
    let body_key = match (c.ended, c.live) {
        (true, _) => "rail.close.bodyEnded",
        (false, true) => "rail.close.bodyLive",
        (false, false) => "rail.close.body",
    };
    let ok_key = if c.ended { "rail.close.dismiss" } else { "rail.close.ok" };
    let footer = kit::button_row()
        .child(kit::caption(t(cx, body_key), cx).flex_1())
        .child(
            kit::button("close-cancel", None, t(cx, "rail.close.cancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
        )
        .child(kit::button("close-ok", None, t(cx, ok_key), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, window, cx| this.confirm_close(window, cx))));
    let title = t_args(cx, "rail.close.title", &[("title", c.title.clone())]);
    kit::dialog(Icon::Close, title, kit::code_block(SharedString::from(c.session.clone()), cx), footer, cx)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .into_any_element()
}

impl Root {
    pub fn request_close(&mut self, id: &str, _window: &mut Window, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let Some(term) = vm.state_of(id).and_then(|(_, s)| s.terminal(id)) else { return };
        let ended = term.ended_at.is_some();
        let open = self.workspace.read(cx).has_session(id);
        if !ended && !open {
            return;
        }
        let live = matches!(session_status(term), Status::Working | Status::Waiting);
        self.overlay = Some(Overlay::Confirm(ConfirmClose { session: id.to_owned(), title: session_title(term), live, ended }));
        cx.notify();
    }

    pub fn confirm_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::Confirm(c)) = self.overlay.take() else { return };
        self.workspace.update(cx, |w, cx| w.close_session(&c.session, window, cx));
        if c.ended {
            self.vm.update(cx, |m, cx| m.dismiss(&c.session, cx));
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
