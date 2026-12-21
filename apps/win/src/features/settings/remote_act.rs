use super::data::read_args;
use super::pages::SettingsPage;
use super::view::SettingsView;
use crate::ui::i18n::t_args;
use crate::ui::kit;
use crate::vm::channels::{self, ChannelEvent, Load, str_of};
use crate::vm::remote_model::{GUARD, STATUS, now_secs, rev_of};
use crate::vm::remote_share::{GUEST, RELAY, guest_links, panes};
use gpui::{App, Context, Div, prelude::*};
use serde_json::Value;

pub const CHANGED: &str = "ccm:remote-changed";

pub fn fail_code(v: &Value) -> Option<String> {
    match v {
        Value::Bool(false) => Some("failed".to_owned()),
        Value::Object(o) if o.get("ok") == Some(&Value::Bool(false)) => Some(str_of(v, "error").unwrap_or("failed").to_owned()),
        _ => None,
    }
}

fn relay_sig(v: &Value) -> String {
    format!("{}|{}", str_of(v, "relay").unwrap_or(""), str_of(v, "relayUrl").unwrap_or(""))
}

impl SettingsView {
    pub(super) fn remote_reload(&mut self, keys: &[&'static str], cx: &mut Context<Self>) {
        for k in keys {
            self.fetch(k, read_args(k), cx);
        }
    }

    pub(super) fn remote_do(&mut self, channel: &'static str, args: Vec<Value>, reload: &'static [&'static str], cx: &mut Context<Self>, done: impl FnOnce(&mut Self, &Value, &mut Context<Self>) + 'static) {
        if self.remote.busy.is_some() {
            return;
        }
        self.remote.busy = Some(channel);
        self.remote.failed = None;
        cx.notify();
        channels::request(cx, channel, args, move |this, reply, cx| {
            this.remote.busy = None;
            match reply {
                Ok(v) => {
                    this.remote.failed = fail_code(&v);
                    done(this, &v, cx);
                }
                Err(e) => this.error = Some(e),
            }
            this.remote_reload(reload, cx);
            cx.notify();
        });
    }

    pub(super) fn remote_store(&mut self, channel: &'static str, v: Value, cx: &mut Context<Self>) {
        self.remote.seq.issue(channel);
        self.data.insert(channel, Load::Ready(v));
        self.after_remote_fetch(channel, cx);
    }

    pub(super) fn after_remote_fetch(&mut self, channel: &str, cx: &mut Context<Self>) {
        if channel != GUEST {
            return;
        }
        let links = guest_links(self.value(GUEST).unwrap_or(&Value::Null));
        self.remote.prune_created(&links, now_secs());
        self.remote.set_panes(panes(cx));
    }

    pub(super) fn remote_busy(&self) -> bool {
        self.remote.busy.is_some()
    }

    pub(super) fn on_remote_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != CHANGED || ev.payload.get("devices").is_none() {
            return;
        }
        let old = self.value(STATUS).map(relay_sig);
        self.remote_store(STATUS, ev.payload.clone(), cx);
        if self.page == SettingsPage::Remote {
            self.remote.set_panes(panes(cx));
            let (g, q) = (rev_of(&ev.payload, "guardRev"), rev_of(&ev.payload, "guestRev"));
            if g != self.remote.guard_rev {
                self.remote.guard_rev = g;
                self.fetch(GUARD, read_args(GUARD), cx);
            }
            if q != self.remote.guest_rev {
                self.remote.guest_rev = q;
                self.fetch(GUEST, read_args(GUEST), cx);
            }
            if old.as_deref() != Some(relay_sig(&ev.payload).as_str()) {
                self.fetch(RELAY, Vec::new(), cx);
            }
        }
        cx.notify();
    }
}

pub fn failed_banner(code: Option<&str>, cx: &App) -> Option<Div> {
    let code = code?;
    Some(kit::banner(crate::ui::icons::Icon::Error, crate::vm::status::Status::Error, cx).child(t_args(cx, "remote.failed", &[("code", code.to_owned())])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn failure_codes_from_replies() {
        assert_eq!(fail_code(&json!(false)), Some("failed".to_owned()));
        assert_eq!(fail_code(&json!(true)), None);
        assert_eq!(fail_code(&json!({ "ok": false, "error": "no_relay" })), Some("no_relay".to_owned()));
        assert_eq!(fail_code(&json!({ "ok": false })), Some("failed".to_owned()));
        assert_eq!(fail_code(&json!({ "ok": true })), None);
    }

    #[test]
    fn relay_signature_tracks_state_and_url() {
        assert_ne!(relay_sig(&json!({ "relay": "off" })), relay_sig(&json!({ "relay": "online" })));
        assert_eq!(relay_sig(&json!({ "relay": "online", "relayUrl": "u", "port": 1 })), relay_sig(&json!({ "relay": "online", "relayUrl": "u" })));
    }
}

#[cfg(test)]
#[path = "remote_flows.rs"]
mod flows;
