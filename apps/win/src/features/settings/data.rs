use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::vm::channels::{self, Load};
use gpui::{App, Context, Div};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Store(&'static str),
    Refetch(&'static str),
    Note,
}

pub fn failure_of(v: &Value) -> Option<&'static str> {
    (v.get("ok") == Some(&Value::Bool(false))).then_some("set.actionFailed")
}

pub fn page_channels(page: &str) -> &'static [&'static str] {
    match page {
        "general" => &["ccm:login-item", "ccm:awake-state"],
        "workspace" => &["ccm:prompts-get"],
        "notify" => &["ccm:telegram-state", "ccm:phone-state"],
        "remote" => &["ccm:remote-status", "ccm:remote-guard", "ccm:remote-relay-status", "ccm:remote-push-status", "ccm:remote-guest", "ccm:remote-install", "ccm:telegram-state", "ccm:dev-snapshot", "ccm:gh-accounts"],
        "devices" => &["ccm:dev-snapshot"],
        "accounts" => &["ccm:accounts-list"],
        "integrations" => &["ccm:gh-accounts", "ccm:capture-get"],
        "data" => &["ccm:agentdata-state", crate::vm::file_access::FULL_ACCESS],
        "about" => &["ccm:update-state"],
        _ => &[],
    }
}

pub(super) fn read_args(channel: &str) -> Vec<Value> {
    match channel {
        "ccm:login-item" => vec![Value::Null],
        crate::vm::file_access::FULL_ACCESS => crate::vm::file_access::read_args(),
        crate::vm::remote_model::GUARD => crate::vm::remote_model::guard_get(),
        crate::vm::remote_share::GUEST => crate::vm::remote_share::guest_list(),
        crate::vm::remote_share::INSTALL => crate::vm::remote_share::install_op("get"),
        _ => Vec::new(),
    }
}

impl SettingsView {
    pub(super) fn load_page(&mut self, cx: &mut Context<Self>) {
        for ch in page_channels(self.page.id()) {
            self.fetch(ch, read_args(ch), cx);
        }
    }

    pub fn fetch(&mut self, channel: &'static str, args: Vec<Value>, cx: &mut Context<Self>) {
        if !matches!(self.data.get(channel), Some(Load::Ready(_))) {
            self.data.insert(channel, Load::Loading);
        }
        let seq = self.remote.seq.issue(channel);
        channels::request(cx, channel, args, move |this, r, cx| {
            if !this.remote.seq.fresh(channel, seq) {
                return;
            }
            this.data.insert(channel, Load::from_reply(r, Value::clone));
            this.after_remote_fetch(channel, cx);
            cx.notify();
        });
        cx.notify();
    }

    pub fn act(&mut self, channel: &'static str, args: Vec<Value>, then: Then, cx: &mut Context<Self>) {
        self.busy = Some(channel);
        self.error = None;
        cx.notify();
        channels::request(cx, channel, args, move |this, r, cx| {
            this.busy = None;
            match (r, then) {
                (Ok(v), Then::Store(key)) => {
                    this.remote.seq.issue(key);
                    this.data.insert(key, Load::Ready(v));
                }
                (Ok(v), Then::Refetch(key)) => {
                    this.note = failure_of(&v);
                    this.fetch(key, read_args(key), cx);
                }
                (Ok(v), Then::Note) => this.note = failure_of(&v).or(Some("set.done")),
                (Err(e), _) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    pub fn data(&self, channel: &str) -> &Load<Value> {
        self.data.get(channel).unwrap_or(&Load::Idle)
    }

    pub fn value(&self, channel: &str) -> Option<&Value> {
        self.data(channel).ready()
    }
}

pub fn state_line(load: &Load<Value>, cx: &App) -> Option<Div> {
    match load {
        Load::Failed(e) => Some(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
        Load::Loading | Load::Idle => Some(kit::shimmer(1, cx)),
        Load::Ready(_) => None,
    }
}

pub fn yes_no(on: bool, cx: &App) -> Div {
    kit::caption(t(cx, if on { "set.yes" } else { "set.no" }), cx)
}

pub fn label_value(label: gpui::SharedString, value: impl Into<gpui::SharedString>, cx: &App) -> Div {
    kit::setting_row(label, None, kit::mono(value.into(), kit::Tone::Secondary, cx), cx)
}


pub fn card_of(rows: Vec<Div>, cx: &App) -> Div {
    super::look::card_of(rows, cx)
}
