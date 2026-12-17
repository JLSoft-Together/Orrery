use super::update_model::{UpdateSnapshot, megabytes};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize, Feedback, Spinner, Tone, e2e_id, mark, switch};
use crate::ui::tokens::Space;
use crate::vm::channels::{self, ChannelEvent, Load};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};

pub const STATE: &str = "ccm:update-state";
pub const EVENT: &str = "ccm:update-event";

type Act = (&'static str, Icon, &'static str, ButtonKind, &'static str);

impl SettingsView {
    pub fn update_snapshot(&self) -> Option<UpdateSnapshot> {
        self.data(STATE).ready().map(UpdateSnapshot::from_value)
    }

    pub fn update_confirm_open(&self) -> bool {
        self.update_confirm
    }

    pub(super) fn on_update_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name == EVENT && ev.payload.is_object() {
            self.data.insert(STATE, Load::Ready(ev.payload.clone()));
            cx.notify();
        }
    }

    pub fn update_call(&mut self, channel: &'static str, args: Vec<Value>, cx: &mut Context<Self>) {
        if self.update_wait.is_active() {
            return;
        }
        self.update_wait.begin();
        self.update_channel = Some(channel);
        self.error = None;
        let next = self.update_wait.next_delay();
        kit::follow(cx, |v: &SettingsView| &v.update_wait, next);
        cx.notify();
        channels::request(cx, channel, args, move |this, reply, cx| {
            this.update_wait.end();
            this.update_channel = None;
            match reply {
                Ok(v) if v.is_object() => {
                    this.data.insert(STATE, Load::Ready(v));
                }
                Ok(_) => {}
                Err(e) => this.error = Some(e),
            }
            if channel == "ccm:update-install" {
                this.update_confirm = false;
            }
            cx.notify();
        });
    }

    pub fn request_install(&mut self, cx: &mut Context<Self>) {
        if self.update_snapshot().is_some_and(|s| s.can_install()) && !self.update_wait.is_active() {
            self.update_confirm = true;
            cx.notify();
        }
    }

    pub fn confirm_install(&mut self, cx: &mut Context<Self>) {
        if self.update_confirm {
            self.update_call("ccm:update-install", Vec::new(), cx);
        }
    }

    pub fn dismiss_install(&mut self, cx: &mut Context<Self>) {
        if self.update_confirm && !self.update_wait.is_active() {
            self.update_confirm = false;
            cx.notify();
        }
    }

    fn button_feedback(&self, channel: &'static str) -> (bool, Feedback) {
        let mine = self.update_channel == Some(channel);
        (self.update_wait.is_active() && !mine, if mine { self.update_wait.feedback() } else { Feedback::IDLE })
    }

    fn update_button(&self, (name, icon, key, kind, channel): Act, cx: &mut Context<Self>) -> Button {
        let (off, fb) = self.button_feedback(channel);
        Button::new(name, t(cx, key)).icon(icon).kind(kind).disabled(off).feedback(fb)
    }

    fn call_button(&self, act: Act, args: Vec<Value>, cx: &mut Context<Self>) -> Button {
        let channel = act.4;
        let this = cx.entity();
        self.update_button(act, cx).on_click(move |_, cx| {
            let args = args.clone();
            this.update(cx, |v, cx| v.update_call(channel, args, cx));
        })
    }

    fn progress_block(&self, s: &UpdateSnapshot, cx: &mut Context<Self>) -> Div {
        let mut col = div().flex().flex_col().gap(Space::XS);
        let total = megabytes(s.total_or_asset());
        match s.fraction() {
            Some(f) => {
                let pct = s.percent().unwrap_or(0);
                let node = mark(e2e_id("progress", "update"), "progressbar").value(pct.to_string());
                col = col.child(kit::caption(t_args(cx, "upd.downloadingPct", &[("pct", pct.to_string())]), cx)).child(kit::progress(f, Tone::Accent, cx).children(node));
                col = col.child(kit::caption(t_args(cx, "upd.progress", &[("done", megabytes(s.received)), ("total", total), ("speed", megabytes(s.bps))]), cx));
            }
            None => {
                let node = mark(e2e_id("progress", "update"), "progressbar").value("unknown");
                col = col.child(Spinner::new("update-unknown", t(cx, "upd.downloadingUnknown"))).children(node);
                col = col.child(kit::caption(t_args(cx, "upd.progressUnknown", &[("done", megabytes(s.received)), ("speed", megabytes(s.bps))]), cx));
            }
        }
        col
    }

    fn release_block(&self, s: &UpdateSnapshot, cx: &mut Context<Self>) -> Div {
        let version = s.version.clone().unwrap_or_default();
        let mut col = div().flex().flex_col().gap(Space::SM).child(kit::strong(t_args(cx, "upd.available", &[("version", version.clone())]), Tone::Primary, cx));
        if s.asset_size > 0 {
            col = col.child(kit::caption(t_args(cx, "upd.size", &[("mb", megabytes(s.asset_size))]), cx));
        }
        if !s.notes.trim().is_empty() {
            col = col.child(kit::caption(SharedString::from(s.notes.clone()), cx).line_clamp(6));
        }
        if s.downloading() {
            col = col.child(self.progress_block(s, cx));
        } else if s.ready() && !s.page_only() {
            col = col.child(kit::notice(t(cx, "upd.ready"), cx));
        } else if s.installing() {
            col = col.child(Spinner::new("update-installing", t(cx, "upd.installing")));
        }
        col.child(self.release_actions(s, cx))
    }

    fn release_actions(&self, s: &UpdateSnapshot, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().items_center().gap(Space::MD);
        let version = s.version.clone().unwrap_or_default();
        let page = |this: &Self, kind, cx: &mut Context<Self>| this.call_button(("update-page", Icon::Link, "upd.openPage", kind, "ccm:update-page"), Vec::new(), cx);
        if s.downloading() {
            row = row.child(self.call_button(("update-cancel", Icon::Close, "upd.cancel", ButtonKind::Secondary, "ccm:update-cancel"), Vec::new(), cx));
        } else if s.ready() && !s.page_only() {
            let this = cx.entity();
            let b = self
                .update_button(("update-restart", Icon::Refresh, "upd.restart", ButtonKind::Primary, "ccm:update-install"), cx)
                .on_click(move |_, cx| this.update(cx, |v, cx| v.request_install(cx)));
            row = row.child(b);
        } else if s.page_only() && !s.installing() {
            row = row.child(page(self, ButtonKind::Primary, cx));
        } else if !s.installing() {
            row = row.child(self.call_button(("update-download", Icon::Download, "upd.download", ButtonKind::Primary, "ccm:update-download"), Vec::new(), cx));
            row = row.child(self.call_button(("update-skip", Icon::Minus, "upd.skip", ButtonKind::Ghost, "ccm:update-skip"), vec![json!(version)], cx));
        }
        if s.show_file() {
            row = row.child(self.call_button(("update-reveal", Icon::Folder, "upd.showFile", ButtonKind::Secondary, "ccm:update-reveal"), Vec::new(), cx));
        }
        row
    }

    fn status_text(&self, s: &UpdateSnapshot, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(key) = s.error_key() {
            let text = t(cx, key);
            let node = mark(e2e_id("banner", "update"), "alert").label(text.clone()).value(s.error.clone().unwrap_or_default());
            return Some(kit::banner(Icon::Error, Status::Error, cx).child(text).children(node).into_any_element());
        }
        if s.has_release() || s.checking() {
            return None;
        }
        let key = if s.checked_at.is_some() { "upd.upToDate" } else { "upd.neverChecked" };
        Some(kit::caption(t(cx, key), cx).into_any_element())
    }

    pub(super) fn update_card(&mut self, cx: &mut Context<Self>) -> Div {
        let load = self.data(STATE).clone();
        let col = crate::features::settings::look::group(t(cx, "set.about.update"), cx);
        if let Some(line) = super::data::state_line(&load, cx) {
            return col.child(line);
        }
        let s = UpdateSnapshot::from_value(load.ready().unwrap_or(&Value::Null));
        let hint = s.checked_label().map(|c| t_args(cx, "upd.checkedAt", &[("time", c)]));
        let check = self.call_button(("update-check", Icon::Refresh, "upd.check", ButtonKind::Secondary, "ccm:update-check"), Vec::new(), cx).disabled(s.busy() && !s.checking());
        let mut rows = vec![kit::setting_row(t_args(cx, "upd.current", &[("version", s.current.clone())]), hint, check, cx)];
        if s.dev_build() {
            rows.push(kit::caption(t(cx, "upd.devHint"), cx));
        }
        rows.extend(self.status_text(&s, cx).map(|e| div().child(e)));
        if s.has_release() {
            rows.push(self.release_block(&s, cx));
        }
        let this = cx.entity();
        let auto_node = mark(e2e_id("switch", "update-auto"), "switch").value(if s.auto_check { "on" } else { "off" }).enabled(!self.update_wait.is_active());
        let auto = switch("update-auto", s.auto_check, !self.update_wait.is_active(), cx).children(auto_node).on_click({
            let on = !s.auto_check;
            move |_, _, cx| this.update(cx, |v, cx| v.update_call("ccm:update-auto", vec![json!(on)], cx))
        });
        rows.push(kit::setting_row(t(cx, "upd.autoCheck"), Some(t(cx, "upd.autoCheckHint")), auto, cx));
        self.flash_row("update", col.child(super::data::card_of(rows, cx)), cx)
    }

    pub(super) fn update_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.update_confirm {
            return None;
        }
        let version = self.update_snapshot().and_then(|s| s.version).unwrap_or_default();
        let fb = self.update_wait.feedback();
        let (this_close, this_ok) = (cx.entity(), cx.entity());
        let cancel = Button::new("update-quit-cancel", t(cx, "upd.quit.cancel"))
            .kind(ButtonKind::Secondary)
            .disabled(fb.blocks_input())
            .on_click(move |_, cx| this_close.update(cx, |v, cx| v.dismiss_install(cx)));
        let ok =
            Button::new("update-quit-ok", t(cx, "upd.quit.confirm")).kind(ButtonKind::Danger).feedback(fb).on_click(move |_, cx| this_ok.update(cx, |v, cx| v.confirm_install(cx)));
        let footer = div().flex().items_center().gap(Space::MD).child(cancel).child(ok);
        let body = kit::body(t_args(cx, "upd.quit.message", &[("version", version)]), cx);
        let this = cx.entity();
        let d = Dialog::new("update-quit", Icon::Refresh, t(cx, "upd.quit.title"), body, footer)
            .size(DialogSize::Md)
            .danger(true)
            .feedback(fb, Some(t(cx, "upd.installing")))
            .on_close(move |_, cx| this.update(cx, |v, cx| v.dismiss_install(cx)));
        Some(d.into_any_element())
    }
}
