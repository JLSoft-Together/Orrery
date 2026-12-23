use super::data::{Then, card_of, label_value, state_line, yes_no};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use gpui::{AnyElement, Context, Div, IntoElement, PromptLevel, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Paired {
    pub id: String,
    pub name: String,
    pub role: String,
    pub connected: bool,
    pub platform: String,
}

pub fn paired(v: &Value) -> Vec<Paired> {
    list_of(v, "devices")
        .iter()
        .filter_map(|d| {
            let id = str_of(d, "deviceId")?.to_owned();
            let name = str_of(d, "alias").or_else(|| str_of(d, "name")).unwrap_or(&id).to_owned();
            Some(Paired {
                id: id.clone(),
                name,
                role: str_of(d, "role").unwrap_or("full").to_owned(),
                connected: str_of(d, "state") == Some("connected"),
                platform: str_of(d, "platform").unwrap_or("").to_owned(),
            })
        })
        .collect()
}

impl SettingsView {
    pub(super) fn confirm(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        title: SharedString,
        detail: SharedString,
        ok: SharedString,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let cancel = t(cx, "set.cancel");
        let answer = window.prompt(PromptLevel::Warning, &title, Some(&detail), &[ok.as_ref(), cancel.as_ref()], cx);
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                let _ = this.update(cx, |v, cx| then(v, cx));
            }
        })
        .detach();
    }

    fn remote_status(&self, v: &Value, cx: &mut Context<Self>) -> Div {
        let enabled = bool_of(v, "enabled");
        let toggle = kit::switch("settings-remote-enable", enabled, self.busy.is_none(), cx).on_click(cx.listener(move |this, _, window, cx| {
            if enabled {
                this.act("ccm:remote-enable", vec![json!(false)], Then::Store("ccm:remote-status"), cx);
            } else {
                let (title, detail, ok) = (t(cx, "set.remote.consentTitle"), t(cx, "set.remote.consentBody"), t(cx, "set.remote.consentOk"));
                this.confirm(window, cx, title, detail, ok, |this, cx| this.act("ccm:remote-enable", vec![json!(true)], Then::Store("ccm:remote-status"), cx));
            }
        }));
        let mut rows = vec![self.flash_row("remote", kit::setting_row(t(cx, "set.remote.enable"), Some(t(cx, "set.remote.enableHint")), toggle, cx), cx)];
        if let Some(e) = str_of(v, "error") {
            rows.push(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(SharedString::from(e.to_owned())));
        }
        let note = (!enabled).then(|| kit::notice(t(cx, "set.remote.note"), cx));
        super::look::stack().child(card_of(rows, cx)).children(note)
    }

    fn remote_network(&self, v: &Value, cx: &mut Context<Self>) -> Div {
        let relay = str_of(v, "relay").unwrap_or("off").to_owned();
        let addrs = list_of(v, "addresses").iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
        let port = num_of(v, "port").map_or_else(|| "-".to_owned(), |p| format!("{p:.0}"));
        let awake = self.flash_row("remoteAwake", self.keep_awake_row(v, cx), cx);
        let rows = vec![
            awake,
            kit::setting_row(t(cx, "set.remote.listening"), None, yes_no(bool_of(v, "listening"), cx), cx),
            label_value(t(cx, "set.remote.relay"), t(cx, &format!("set.remote.relay.{relay}")).to_string(), cx),
            label_value(t(cx, "set.remote.address"), if addrs.is_empty() { "-".to_owned() } else { format!("{addrs} : {port}") }, cx),
        ];
        super::look::field(t(cx, "k1.remote.network"), card_of(rows, cx), cx)
    }

    pub(super) fn remote_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let load = self.data("ccm:remote-status").clone();
        if let Some(s) = state_line(&load, cx) {
            return s.into_any_element();
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let failed = super::remote_act::failed_banner(self.remote.failed.as_deref(), cx);
        let col = div().flex().flex_col().gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP).children(failed);
        let col = match self.tab {
            "away" => col.child(self.remote_relay(cx)).child(self.remote_push(&v, cx)).child(self.remote_network(&v, cx)),
            "share" => col.child(self.remote_share(cx)).child(self.remote_apk(cx)),
            "security" => col.child(self.remote_guard_rules(cx)).child(self.remote_access(cx)),
            _ => col.child(super::look::stack().child(self.remote_status(&v, cx)).child(self.remote_phones(&v, cx))),
        };
        col.into_any_element()
    }

    pub(super) fn devices_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let load = self.data("ccm:dev-snapshot").clone();
        let mut col = div().flex().flex_col().gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP).child(kit::notice(t(cx, "set.devices.open"), cx));
        if let Some(s) = state_line(&load, cx) {
            return col.child(s).into_any_element();
        }
        let snap = load.ready().map(crate::vm::devices::parse_snapshot).unwrap_or_default();
        let adb = snap.adb.clone().unwrap_or_else(|| t(cx, "set.devices.noAdb").to_string());
        let mut rows = vec![self.flash_row("devices", label_value(t(cx, "set.devices.adb"), adb, cx), cx)];
        for d in &snap.devices {
            rows.push(label_value(SharedString::from(d.alias.clone().unwrap_or_else(|| if d.name.is_empty() { d.id.clone() } else { d.name.clone() })), d.state.clone(), cx));
        }
        if snap.devices.is_empty() {
            rows.push(kit::caption(t(cx, "set.devices.none"), cx));
        }
        let pair = kit::button("k1-device-pair", Some(Icon::Plus), t(cx, "k1.dev.pair"), kit::ButtonKind::Secondary, true, cx)
            .debug_selector(|| "k1-device-pair".into())
            .on_click(cx.listener(|_, _, _, cx| cx.emit(super::view::SettingsEvent::PairDevice)));
        rows.push(kit::setting_row(t(cx, "k1.dev.wifi"), Some(t(cx, "k1.dev.wifiHint")), pair, cx));
        col = col.child(card_of(rows, cx));
        let on = snap.agent_input != Some(false);
        let toggle = kit::switch("settings-device-agent-input", on, self.busy.is_none(), cx).debug_selector(|| "settings-device-agent-input".into()).on_click(cx.listener(move |this, _, _, cx| this.act("ccm:dev-agent-input", vec![json!(!on)], Then::Refetch("ccm:dev-snapshot"), cx)));
        col = col.child(card_of(vec![kit::setting_row(t(cx, "set.devices.agentInput"), Some(t(cx, "set.devices.agentInputHint")), toggle, cx)], cx));
        col.into_any_element()
    }
}
