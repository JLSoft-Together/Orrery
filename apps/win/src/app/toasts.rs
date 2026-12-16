use super::root::Root;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Elevation, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use core_vm::toasts::{ToastInput, ToastKind};
use gpui::{AnyElement, Context, Global, IntoElement, div, prelude::*};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

pub const EVENT: &str = "ccm:toasts";
pub const NOTE_TOAST_ID: &str = "inbox-none";
pub const NOTE_TOAST_MS: u64 = 6000;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ToastRow {
    pub id: String,
    pub input: ToastInput,
}

pub trait ToastPort: Send + Sync {
    fn dismiss(&self, id: &str);
    fn hold(&self, id: &str, on: bool);
    fn act(&self, id: &str, action: &str);
}

pub struct ToastPorts(pub Arc<dyn ToastPort>);

impl Global for ToastPorts {}

pub fn parse(payload: &Value) -> Vec<ToastRow> {
    let Some(list) = payload.get("toasts").and_then(Value::as_array) else { return Vec::new() };
    list.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect()
}

pub fn esc_closable(row: &ToastRow) -> bool {
    row.input.actions.is_empty()
}

pub fn look(kind: ToastKind) -> (Icon, Status) {
    match kind {
        ToastKind::Info => (Icon::Info, Status::Idle),
        ToastKind::Warning => (Status::Waiting.icon(), Status::Waiting),
        ToastKind::Undo => (Icon::Undo, Status::Idle),
        ToastKind::Break => (Icon::Clock, Status::Idle),
        ToastKind::PhoneFail => (Icon::Phone, Status::Error),
    }
}

fn card(i: usize, row: &ToastRow, port: Option<Arc<dyn ToastPort>>, cx: &mut Context<Root>) -> AnyElement {
    let (ic, status) = look(row.input.kind);
    let mut body = div().flex_1().min_w_0().flex().flex_col().gap(Space::XXS);
    if let Some(title) = row.input.title.as_ref().filter(|s| !s.is_empty()) {
        body = body.child(kit::strong(title.clone(), Tone::Primary, cx));
    }
    body = body.child(kit::body(row.input.text.clone(), cx));
    if let Some(detail) = row.input.detail.as_ref().filter(|s| !s.is_empty()) {
        body = body.child(kit::caption(detail.clone(), cx));
    }
    let id = row.id.clone();
    let close = kit::icon_button(("toast-close", i), Icon::Close, cx)
        .tooltip(kit::tip(t(cx, "toast.close")))
        .on_click(cx.listener(move |this, _, _, cx| this.close_toast(&id, cx)));
    let head = div().flex().items_start().gap(Space::MD).child(kit::icon(ic, Tone::Status(status), cx)).child(body).child(close);
    let mut actions = kit::button_row().justify_end();
    for (n, action) in row.input.actions.iter().enumerate() {
        let (toast, act) = (row.id.clone(), action.id.clone());
        let kind = if action.primary { ButtonKind::Primary } else { ButtonKind::Secondary };
        actions = actions.child(kit::button(("toast-act", i * 8 + n), None, action.label.clone(), kind, true, cx).on_click(cx.listener(move |this, _, _, cx| this.act_toast(&toast, &act, cx))));
    }
    let hold_id = row.id.clone();
    kit::panel(Elevation::Floating, cx)
        .id(("toast", i))
        .w(Size::TOAST_W)
        .p(Space::XL)
        .flex()
        .flex_col()
        .gap(Space::MD)
        .on_hover(move |hovered, _, _| {
            if let Some(p) = &port {
                p.hold(&hold_id, *hovered);
            }
        })
        .child(head)
        .when(!row.input.actions.is_empty(), |d| d.child(actions))
        .into_any_element()
}

impl Root {
    pub fn toasts(&self) -> &[ToastRow] {
        &self.toasts
    }

    pub fn set_toasts(&mut self, mut rows: Vec<ToastRow>, cx: &mut Context<Self>) {
        rows.drain(..rows.len().saturating_sub(core_vm::toasts::MAX_VISIBLE));
        if self.toasts != rows {
            self.toasts = rows;
            cx.notify();
        }
    }

    fn port(cx: &Context<Self>) -> Option<Arc<dyn ToastPort>> {
        cx.try_global::<ToastPorts>().map(|p| p.0.clone())
    }

    pub fn close_toast(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(p) = Self::port(cx) {
            p.dismiss(id);
        }
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    pub fn note_toast(&mut self, text: String, cx: &mut Context<Self>) {
        let input = ToastInput { id: None, kind: ToastKind::Info, text, title: None, detail: None, meta: None, art: None, timeout_ms: None, actions: Vec::new() };
        self.toasts.retain(|t| t.id != NOTE_TOAST_ID);
        self.toasts.push(ToastRow { id: NOTE_TOAST_ID.into(), input });
        let keep = self.toasts.len().saturating_sub(core_vm::toasts::MAX_VISIBLE);
        self.toasts.drain(..keep);
        self.note_timer.set(cx, Duration::from_millis(NOTE_TOAST_MS), |this, cx| {
            this.toasts.retain(|t| t.id != NOTE_TOAST_ID);
            cx.notify();
        });
        cx.notify();
    }

    pub fn close_top_toast(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.toasts.iter().rev().find(|t| esc_closable(t)).map(|t| t.id.clone()) else { return false };
        self.close_toast(&id, cx);
        true
    }

    pub fn act_toast(&mut self, id: &str, action: &str, cx: &mut Context<Self>) {
        if let Some(p) = Self::port(cx) {
            p.act(id, action);
        }
        self.close_toast(id, cx);
    }

    pub(super) fn toast_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.toasts.is_empty() {
            return None;
        }
        let port = Self::port(cx);
        let cards: Vec<AnyElement> = self.toasts.iter().enumerate().map(|(i, r)| card(i, r, port.clone(), cx)).collect();
        Some(div().absolute().right(Space::X4L).bottom(Size::STATUS_BAR + Space::X4L).flex().flex_col().gap(Space::MD).children(cards).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_reads_visible_toasts_and_skips_unreadable_ones() {
        let payload = json!({ "toasts": [
            { "id": "a", "timeoutMs": 6000, "input": { "kind": "break", "text": "Take a break", "actions": [{ "id": "snooze", "label": "Snooze", "primary": true }] } },
            { "id": "b", "input": { "kind": "no-such-kind", "text": "x" } },
            { "id": "c", "input": { "kind": "info", "text": "Saved", "title": "Done" } }
        ] });
        let rows = parse(&payload);
        assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
        assert_eq!(rows[0].input.actions[0].id, "snooze");
        assert!(rows[0].input.actions[0].primary);
        assert_eq!(rows[1].input.title.as_deref(), Some("Done"));
    }

    #[test]
    fn esc_skips_toasts_that_wait_for_an_answer() {
        let rows = parse(&json!({ "toasts": [
            { "id": "q", "input": { "kind": "warning", "text": "Allow?", "actions": [{ "id": "1", "label": "Allow", "primary": true }] } },
            { "id": "i", "input": { "kind": "info", "text": "Saved" } }
        ] }));
        assert!(!esc_closable(&rows[0]) && esc_closable(&rows[1]));
    }

    #[test]
    fn parse_of_garbage_is_empty() {
        assert!(parse(&json!({})).is_empty());
        assert!(parse(&json!({ "toasts": "x" })).is_empty());
        assert!(parse(&Value::Null).is_empty());
    }

    #[test]
    fn every_kind_has_icon_and_status_not_color_alone() {
        for kind in [ToastKind::Info, ToastKind::Warning, ToastKind::Undo, ToastKind::Break, ToastKind::PhoneFail] {
            let (_, status) = look(kind);
            assert_ne!(status, Status::Unknown);
        }
        assert_eq!(look(ToastKind::PhoneFail).1, Status::Error);
        assert_eq!(look(ToastKind::Warning).1, Status::Waiting);
    }
}
