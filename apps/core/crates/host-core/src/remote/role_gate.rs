use std::net::IpAddr;

use serde_json::{json, Value};

use super::config::now_secs;
use super::ctx::Ctx;
use super::dashboard::{error, Phone};
use super::access_log::Entry;
use super::role::Role;
use crate::sync::lock;

impl Ctx {
    pub fn may(&self, device: &str, t: &str) -> bool {
        lock(&self.devices).find(device).is_some_and(|d| d.role.allows(t))
    }

    pub fn record_denied(&self, device: &str, via: &'static str, ip: Option<IpAddr>) {
        let name = lock(&self.devices).find(device).map(|d| d.display_name().to_owned());
        let mut row = Entry::row(now_secs(), ip.map_or_else(|| "?".to_owned(), |ip| ip.to_string()), via, "denied", "role");
        row.device = Some(super::text::shown_name(name.as_deref().unwrap_or(device)));
        row.dev = Some(device.to_owned());
        self.log_row(row);
    }
}

pub fn role_event(role: Role) -> Value {
    json!({ "t": "device.role", "role": role.as_str() })
}

impl Phone {
    pub(super) fn role(&self) -> Role {
        lock(&self.ctx.devices).role_of(&self.device)
    }

    pub(super) fn allowed(&mut self, t: &str) -> bool {
        let role = self.role();
        if role.allows(t) {
            return true;
        }
        if super::role::need_of(t).is_some() {
            self.note_denied();
        }
        false
    }

    pub(super) fn shell_text_denied(&mut self, t: &str, cmd: &Value) -> bool {
        if !super::workspace::WS_TEXT.contains(&t) || self.role() == Role::Full {
            return false;
        }
        if !cmd.get("text").and_then(Value::as_str).is_some_and(super::role::runs_shell) {
            return false;
        }
        self.note_denied();
        true
    }

    pub(super) async fn refuse(&mut self, id: &str, t: &str) -> bool {
        let mut reply = error(Value::from(id), "denied");
        if super::role::need_of(t).is_some() {
            reply["detail"] = Value::from("role");
        }
        self.sec.json(&reply).await
    }

    pub(super) fn note_denied(&mut self) {
        self.ctx.record_denied(&self.device, self.via, self.ip);
    }

    pub(super) async fn send_role(&mut self) -> bool {
        let event = role_event(self.role());
        self.sec.json(&event).await
    }
}
