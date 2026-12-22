use super::data::{card_of, label_value, yes_no};
use super::remote_act::failed_banner;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::remote_model::{STATUS, phones};
use crate::vm::remote_share::{Account, PUSH, Push, RELAY, Relay, accounts, push_content_args, push_device_args, push_test_args};
use gpui::{Context, Div, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};

const RELOAD: &[&str] = &[RELAY, STATUS];
const QUICK: &str = "ccm:remote-relay-quick";
const DEPLOY: &str = "ccm:remote-relay-deploy";
const CLIP: &str = "ccm:remote-relay-clipboard";
const REMOVE: &str = "ccm:remote-relay-remove";
const CANCEL: &str = "ccm:remote-relay-cancel";
const PUSH_DEVICE: &str = "ccm:remote-push-device";
const PUSH_TEST: &str = "ccm:remote-push-test";

fn keep_accounts(this: &mut SettingsView, v: &Value, quick: bool) -> Vec<Account> {
    let list = accounts(v);
    this.remote.accounts = list.clone();
    this.remote.pick_quick = quick;
    if !list.is_empty() && this.remote.failed.as_deref() == Some("pick_account") {
        this.remote.failed = None;
    }
    list
}

impl SettingsView {
    pub(super) fn relay_on(&mut self, from_clipboard: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (title, body, ok) = (t(cx, "remote.relay.onTitle"), t(cx, "remote.relay.onBody"), t(cx, "remote.relay.onOk"));
        self.confirm(window, cx, title, body, ok, move |this, cx| {
            if from_clipboard {
                this.remote_do(CLIP, Vec::new(), RELOAD, cx, |this, v, cx| {
                    let list = keep_accounts(this, v, false);
                    if let [one] = list.as_slice() {
                        this.relay_deploy(one.id.clone(), cx);
                    }
                });
            } else {
                this.remote_do(QUICK, vec![Value::Null], RELOAD, cx, |this, v, _| {
                    keep_accounts(this, v, true);
                });
            }
        });
    }

    fn relay_deploy(&mut self, account: String, cx: &mut Context<Self>) {
        let channel = if self.remote.pick_quick { QUICK } else { DEPLOY };
        self.remote.accounts.clear();
        self.remote_do(channel, vec![json!(account)], RELOAD, cx, |_, _, _| {});
    }

    fn relay_off(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (title, body, ok) = (t(cx, "remote.relay.offTitle"), t(cx, "remote.relay.offBody"), t(cx, "remote.relay.offOk"));
        self.confirm(window, cx, title, body, ok, |this, cx| this.remote_do(REMOVE, vec![json!({ "deleteWorker": false })], RELOAD, cx, |_, _, _| {}));
    }

    fn relay_buttons(&self, relay: &Relay, cx: &mut Context<Self>) -> Div {
        let idle = !self.remote_busy();
        let mut row = div().flex().flex_wrap().gap(Space::SM);
        if relay.busy() || self.remote.busy == Some(QUICK) || self.remote.busy == Some(DEPLOY) {
            let cancel = kit::button("w10-relay-cancel", Some(Icon::Stop), t(cx, "remote.relay.cancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|_, _, _, cx| crate::vm::channels::request(cx, CANCEL, Vec::new(), |_, _, _| {})));
            return row.child(cancel);
        }
        if relay.on() {
            row = row.child(kit::button("w10-relay-off", None, t(cx, "remote.relay.off"), ButtonKind::Danger, idle, cx).on_click(cx.listener(|this, _, window, cx| this.relay_off(window, cx))));
            if relay.account.is_some() {
                row = row.child(kit::button("w10-relay-delete", Some(Icon::Trash), t(cx, "remote.relay.deleteWorker"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(|this, _, _, cx| this.relay_delete_worker(cx))));
            }
            if relay.update {
                row = row.child(
                    kit::button("w10-relay-update", Some(Icon::Refresh), t(cx, "remote.relay.update"), ButtonKind::Secondary, idle, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.remote_do(DEPLOY, vec![json!("")], RELOAD, cx, |_, _, _| {}))),
                );
            }
            return row;
        }
        for (i, a) in self.remote.accounts.iter().enumerate() {
            let id = a.id.clone();
            let label = if a.name.is_empty() { a.id.clone() } else { a.name.clone() };
            row = row.child(kit::button(("w10-relay-acc", i), Some(Icon::Account), SharedString::from(label), ButtonKind::Primary, idle, cx).on_click(cx.listener(move |this, _, _, cx| this.relay_deploy(id.clone(), cx))));
        }
        if !self.remote.accounts.is_empty() {
            return row;
        }
        row.child(kit::button("w10-relay-on", Some(Icon::Globe), t(cx, "remote.relay.on"), ButtonKind::Primary, idle, cx).on_click(cx.listener(|this, _, window, cx| this.relay_on(false, window, cx))))
            .child(kit::button("w10-relay-token", Some(Icon::Key), t(cx, "remote.relay.token"), ButtonKind::Secondary, idle, cx).on_click(cx.listener(|this, _, window, cx| this.relay_on(true, window, cx))))
    }

    pub(super) fn remote_relay(&self, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.relay.title"), cx);
        let load = self.data(RELAY).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let relay = Relay::parse(load.ready().unwrap_or(&Value::Null));
        let mut rows = vec![kit::setting_row(t(cx, "remote.relay.state"), Some(t(cx, "remote.relay.hint")), kit::status_label(relay.status(), t(cx, relay.key()), cx), cx)];
        if let Some(u) = &relay.url {
            rows.push(label_value(t(cx, "remote.relay.url"), u.clone(), cx));
        }
        if let Some(a) = &relay.account {
            rows.push(label_value(t(cx, "remote.relay.account"), a.clone(), cx));
        }
        for code in [&relay.error, &relay.warning].into_iter().flatten() {
            rows.extend(failed_banner(Some(code), cx));
        }
        if !self.remote.accounts.is_empty() {
            rows.push(kit::caption(t(cx, "remote.relay.pick"), cx));
        }
        rows.push(self.relay_buttons(&relay, cx));
        self.flash_row("remoteRelay", col.child(card_of(rows, cx)), cx)
    }

    fn push_content_set(&mut self, id: String, name: String, content: bool, window: &mut Window, cx: &mut Context<Self>) {
        let args = push_content_args(&id, content);
        if !content {
            self.remote_do(PUSH_DEVICE, args, &[STATUS], cx, |_, _, _| {});
            return;
        }
        let title = t_args(cx, "remote.push.includeTitle", &[("name", name.clone())]);
        let body = t_args(cx, "remote.push.includeBody", &[("name", name)]);
        let ok = t(cx, "remote.push.includeOk");
        self.confirm(window, cx, title, body, ok, move |this, cx| this.remote_do(PUSH_DEVICE, args.clone(), &[STATUS], cx, |_, _, _| {}));
    }

    pub(super) fn remote_push(&self, status: &Value, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.push.title"), cx);
        let load = self.data(PUSH).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let push = Push::parse(load.ready().unwrap_or(&Value::Null));
        let mut rows = vec![kit::setting_row(t(cx, "remote.push.configured"), Some(t(cx, "remote.push.setupHint")), yes_no(push.configured, cx), cx)];
        if let Some(p) = &push.project {
            rows.push(label_value(t(cx, "remote.push.project"), p.clone(), cx));
        }
        rows.extend(failed_banner(push.error.as_deref(), cx));
        rows.push(self.push_setup_buttons(push.configured, cx));
        let idle = !self.remote_busy();
        for (i, p) in phones(status).into_iter().enumerate() {
            if !p.has_push() {
                rows.push(label_value(SharedString::from(p.name.clone()), t(cx, "remote.push.none").to_string(), cx));
                continue;
            }
            let (id, id2, on) = (p.id.clone(), p.id.clone(), p.push_on);
            let content = t(cx, if p.push_content { "remote.push.contentOn" } else { "remote.push.contentOff" });
            let hint = t_args(cx, "remote.push.phoneHint", &[("via", p.push.clone()), ("content", content.to_string())]);
            let switch = kit::switch(("w10-push", i), on, idle, cx).on_click(cx.listener(move |this, _, _, cx| this.remote_do(PUSH_DEVICE, push_device_args(&id, !on), &[STATUS], cx, |_, _, _| {})));
            let test = kit::button(("w10-push-test", i), Some(Icon::Bell), t(cx, "remote.push.test"), ButtonKind::Ghost, idle && on && push.configured, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.remote_do(PUSH_TEST, push_test_args(&id2), &[], cx, |_, _, _| {})));
            rows.push(kit::setting_row(SharedString::from(p.name.clone()), Some(hint), div().flex().items_center().gap(Space::SM).child(test).child(switch), cx));
            let (id, name, shown) = (p.id.clone(), p.confirm_name(), p.content_shown());
            let note = t(cx, p.content_note());
            let include = kit::switch(("w10-push-content", i), shown, idle && on && p.content_switchable(), cx)
                .on_click(cx.listener(move |this, _, window, cx| this.push_content_set(id.clone(), name.clone(), !shown, window, cx)));
            let label = t_args(cx, "remote.push.include", &[("name", p.name.clone())]);
            rows.push(kit::setting_row(label, Some(note), include, cx));
        }
        self.flash_row("remotePush", col.child(card_of(rows, cx)), cx)
    }
}
