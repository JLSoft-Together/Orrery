use super::accounts_setup::{Note, Section};
use super::data::{card_of, label_value, state_line};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::setup_deepseek as ds;
use crate::vm::status::Status;
use core_vm::deepseek::gate::DeepSeekStatus;
use gpui::{Context, Div, div, prelude::*};
use serde_json::{Value, json};

impl SettingsView {
    pub fn deepseek(&self) -> Option<DeepSeekStatus> {
        self.value(ds::STATUS).map(ds::parse)
    }

    fn refresh_ds(&mut self, cx: &mut Context<Self>) {
        self.fetch(ds::STATUS, vec![Value::Bool(true)], cx);
    }

    pub fn install_deepseek(&mut self, cx: &mut Context<Self>) {
        self.setup_call(
            Section::DeepSeek,
            ds::INSTALL,
            Vec::new(),
            None,
            |this, _, cx| {
                this.ok_note(Section::DeepSeek, "w9.ds.installed");
                this.refresh_ds(cx);
            },
            cx,
        );
    }

    pub fn cancel_deepseek(&mut self, cx: &mut Context<Self>) {
        self.setup_call(Section::DeepSeek, ds::CANCEL, Vec::new(), None, |_, _, _| {}, cx);
    }

    pub fn login_deepseek(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.take_secret(Section::DeepSeek, cx) else {
            self.set_note(Section::DeepSeek, Some(Note { key: "w9.err.empty", ok: false, detail: None }));
            cx.notify();
            return;
        };
        let args = ds::key_args(&key);
        self.setup_call(
            Section::DeepSeek,
            ds::LOGIN,
            args,
            Some(key),
            |this, _, cx| {
                this.ok_note(Section::DeepSeek, "w9.ds.loggedIn");
                this.refresh_ds(cx);
            },
            cx,
        );
    }

    pub fn logout_deepseek(&mut self, cx: &mut Context<Self>) {
        self.setup_call(
            Section::DeepSeek,
            ds::LOGOUT,
            Vec::new(),
            None,
            |this, _, cx| {
                this.ok_note(Section::DeepSeek, "w9.ds.loggedOut");
                this.refresh_ds(cx);
            },
            cx,
        );
    }

    pub fn telemetry_deepseek(&mut self, on: bool, cx: &mut Context<Self>) {
        self.setup_call(Section::DeepSeek, ds::TELEMETRY, vec![json!(on)], None, |this, _, cx| this.refresh_ds(cx), cx);
    }

    pub fn sync_deepseek(&mut self, cx: &mut Context<Self>) {
        self.setup_call(
            Section::DeepSeek,
            ds::SYNC,
            Vec::new(),
            None,
            |this, _, cx| {
                this.ok_note(Section::DeepSeek, "w9.ds.synced");
                this.refresh_ds(cx);
            },
            cx,
        );
    }

    fn ds_steps(&self, s: &DeepSeekStatus, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(Space::XL).py(Space::SM);
        for st in ds::steps(s) {
            let status = match st.state {
                core_vm::deepseek::gate::SetupStepState::Done => Status::Done,
                core_vm::deepseek::gate::SetupStepState::Next => Status::Waiting,
                core_vm::deepseek::gate::SetupStepState::Todo => Status::Idle,
            };
            row = row.child(kit::status_label(status, t(cx, ds::step_key(st.id)), cx));
        }
        row
    }

    pub(super) fn deepseek_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data(ds::STATUS).clone();
        let col = super::look::group(t(cx, "set.int.deepseek"), cx);
        if let Some(s) = state_line(&load, cx) {
            return col.child(s);
        }
        let s = self.deepseek().unwrap_or_default();
        let idle = self.idle(Section::DeepSeek) && s.busy.is_none();
        let mut rows = vec![self.ds_steps(&s, cx)];
        if !s.installed {
            let install = kit::button("w9-ds-install", Some(Icon::Download), t(cx, "w9.ds.install"), ButtonKind::Primary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.install_deepseek(cx)));
            rows.push(kit::setting_row(t(cx, "set.int.installed"), Some(t(cx, "w9.ds.installHint")), install, cx));
        } else {
            rows.push(label_value(t(cx, "set.int.version"), s.version.clone().unwrap_or_else(|| "-".into()), cx));
            if s.logged_in == Some(true) {
                let out = kit::button("w9-ds-logout", None, t(cx, "w9.ds.logout"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(|this, _, _, cx| this.logout_deepseek(cx)));
                rows.push(kit::setting_row(t(cx, "set.int.loggedIn"), None, div().flex().items_center().gap(Space::MD).child(kit::status_label(Status::Done, t(cx, "set.yes"), cx)).child(out), cx));
            } else {
                rows.push(div().flex().flex_col().gap(Space::SM).py(Space::SM).child(kit::body(t(cx, "w9.ds.keyTitle"), cx)).child(kit::caption(t(cx, "w9.ds.keyHelp"), cx)).child(self.secret_row(
                    Section::DeepSeek,
                    "w9-ds-login",
                    "w9.ds.login",
                    true,
                    Self::login_deepseek,
                    cx,
                )));
            }
            let tel = s.telemetry.unwrap_or(false);
            let sw = kit::switch("w9-ds-telemetry", tel, idle && s.telemetry.is_some(), cx).on_click(cx.listener(move |this, _, _, cx| this.telemetry_deepseek(!tel, cx)));
            rows.push(kit::setting_row(t(cx, "w9.ds.telemetry"), Some(t(cx, "w9.ds.telemetryHint")), sw, cx));
            let sync = kit::button("w9-ds-sync", Some(Icon::Refresh), t(cx, "w9.ds.sync"), ButtonKind::Secondary, idle && s.logged_in == Some(true), cx).on_click(cx.listener(|this, _, _, cx| this.sync_deepseek(cx)));
            rows.push(kit::setting_row(t(cx, ds::sync_key(s.sync)), Some(t(cx, "w9.ds.syncHint")), sync, cx));
        }
        let installing = self.setup_busy(Section::DeepSeek) == Some(ds::INSTALL) || s.busy.as_deref() == Some("install");
        if s.busy.is_some() || installing {
            let mut row = div().flex().flex_wrap().items_center().gap(Space::MD).py(Space::SM).child(div().flex_1().min_w_0().child(kit::status_label(Status::Working, t(cx, "w9.ds.busy"), cx)));
            if installing {
                row = row.child(kit::button("w9-ds-install-cancel", None, t(cx, "w9.ds.cancelInstall"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_deepseek(cx))));
            }
            rows.push(row);
        }
        rows.extend(self.note_line(Section::DeepSeek, cx));
        self.flash_row("deepseek", col.child(card_of(rows, cx)), cx)
    }
}
