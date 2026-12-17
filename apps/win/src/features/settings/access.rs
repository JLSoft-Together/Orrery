use super::data::card_of;
use super::pages::rows::named_id;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::channels;
use crate::vm::file_access::{self, FORGET_GRANTS, FORGOTTEN_MS, FULL_ACCESS, Switch};
use gpui::{Context, Div, prelude::*};
use std::time::Duration;

impl SettingsView {
    pub fn full_access(&self) -> Switch {
        file_access::switch_of(self.data(FULL_ACCESS))
    }

    pub fn access_busy(&self) -> bool {
        self.access_busy
    }

    pub fn grants_forgotten(&self) -> bool {
        self.grants_done
    }

    pub fn set_full_access(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.access_busy || !matches!(self.full_access(), Switch::On | Switch::Off) {
            return;
        }
        self.access_busy = true;
        cx.notify();
        channels::request(cx, FULL_ACCESS, file_access::set_args(on), |this, reply, cx| {
            this.access_busy = false;
            this.data.insert(FULL_ACCESS, file_access::load_of(reply));
            cx.notify();
        });
    }

    pub fn forget_grants(&mut self, cx: &mut Context<Self>) {
        if self.grants_busy || self.grants_done {
            return;
        }
        self.grants_busy = true;
        self.error = None;
        cx.notify();
        channels::request(cx, FORGET_GRANTS, Vec::new(), |this, reply, cx| {
            this.grants_busy = false;
            match file_access::forgotten(reply) {
                Ok(()) => {
                    this.grants_done = true;
                    kit::delayed(cx, Duration::from_millis(FORGOTTEN_MS), |v, cx| {
                        v.grants_done = false;
                        cx.notify();
                    });
                }
                Err(e) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    fn full_access_row(&self, cx: &mut Context<Self>) -> Div {
        let label = t(cx, "settings.fullAccess");
        let state = self.full_access();
        let row = match state {
            Switch::Loading => kit::setting_row(label, None, kit::shimmer(1, cx).w(crate::ui::tokens::Size::SWITCH_W), cx),
            Switch::Locked(e) => kit::setting_row(label, Some(t_args(cx, e.key(), &[("detail", e.detail())])), kit::caption(t(cx, "set.access.locked"), cx), cx),
            Switch::On | Switch::Off => {
                let on = state == Switch::On;
                let switch = kit::switch(named_id("fullAccess"), on, !self.access_busy, cx)
                    .track_focus(&self.access_focus)
                    .debug_selector(|| "settings-full-access".to_owned())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&this.access_focus, cx);
                        this.set_full_access(!on, cx);
                    }));
                kit::setting_row(label, Some(t(cx, "settings.fullAccessHint")), switch, cx)
            }
        };
        self.flash_row("fullAccess", row, cx)
    }

    fn forget_row(&self, cx: &mut Context<Self>) -> Div {
        let done = self.grants_done;
        let (icon, text) = if done { (Icon::Check, "settings.forgetGrantsDone") } else { (Icon::Trash, "set.access.forget") };
        let enabled = !done && !self.grants_busy;
        let button = kit::button(named_id("forgetGrants"), Some(icon), t(cx, text), ButtonKind::Secondary, enabled, cx)
            .tab_index(0)
            .debug_selector(|| "settings-forget-grants".to_owned())
            .on_click(cx.listener(|this, _, _, cx| this.forget_grants(cx)));
        let row = kit::setting_row(t(cx, "settings.forgetGrants"), Some(t(cx, "settings.forgetGrantsHint")), button, cx);
        self.flash_row("forgetGrants", row, cx)
    }

    pub(super) fn access_section(&self, cx: &mut Context<Self>) -> Div {
        let rows = vec![self.full_access_row(cx), self.forget_row(cx)];
        crate::features::settings::look::group(t(cx, "set.data.access"), cx).child(card_of(rows, cx))
    }
}
