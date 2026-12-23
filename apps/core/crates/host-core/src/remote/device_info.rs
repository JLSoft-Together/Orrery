use serde_json::Value;

use super::devices::{Device, Devices};
use super::pair::is_hidden;

pub const MAX_VERSION: usize = 16;
pub const MAX_MODEL: usize = 40;
pub const MAX_CAPS: usize = 32;
pub const MAX_CAP_LEN: usize = 32;
pub const MAX_INSTALL_ID: usize = 64;

pub fn clean_text(raw: &str, max: usize) -> Option<String> {
    let text = raw.trim();
    let ok = !text.is_empty() && text.chars().count() <= max && text.chars().all(|c| !c.is_control() && !is_hidden(c));
    ok.then(|| text.to_owned())
}

fn text_field(hello: &Value, key: &str, max: usize) -> Option<String> {
    match hello.get(key)? {
        Value::String(s) => clean_text(s, max),
        Value::Number(n) => clean_text(&n.to_string(), max),
        _ => None,
    }
}

pub fn parse_caps(hello: &Value) -> Vec<String> {
    let Some(list) = hello.get("caps").and_then(Value::as_array) else { return Vec::new() };
    let mut caps: Vec<String> = Vec::new();
    for cap in list.iter().filter_map(Value::as_str).filter(|c| !c.is_empty() && c.len() <= MAX_CAP_LEN && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')) {
        if caps.len() < MAX_CAPS && !caps.iter().any(|c| c == cap) {
            caps.push(cap.to_owned());
        }
    }
    caps
}

impl Device {
    pub fn apply_hello(&mut self, hello: &Value) -> bool {
        let before = self.clone();
        for (slot, key, max) in [
            (&mut self.app_version, "appVersion", MAX_VERSION),
            (&mut self.app_build, "appBuild", MAX_VERSION),
            (&mut self.model, "model", MAX_MODEL),
            (&mut self.os, "os", MAX_MODEL),
        ] {
            if let Some(value) = text_field(hello, key, max) {
                *slot = Some(value);
            }
        }
        if let Some(id) = hello.get("installId").and_then(Value::as_str).filter(|s| install_id_ok(s)) {
            self.install_id = Some(id.to_owned());
        }
        *self != before
    }

    pub fn same_phone(&self, other: &Device) -> bool {
        fn filled(v: &Option<String>) -> Option<&str> {
            v.as_deref().filter(|s| !s.is_empty())
        }
        if filled(&self.install_id).is_some_and(|id| filled(&other.install_id) == Some(id)) {
            return true;
        }
        let name = self.name.trim();
        !name.is_empty() && name.eq_ignore_ascii_case(other.name.trim()) && filled(&self.model).is_some_and(|m| filled(&other.model).is_some_and(|o| o.eq_ignore_ascii_case(m)))
    }
}

pub fn install_id_ok(s: &str) -> bool {
    (8..=MAX_INSTALL_ID).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Devices {
    pub fn set_info(&mut self, id: &str, hello: &Value) {
        if self.update(id, |d| d.apply_hello(hello)) {
            self.save();
        }
    }

    pub fn first_info(&self, id: &str) -> bool {
        self.find(id).is_some_and(|d| d.model.is_none() && d.install_id.is_none())
    }

    pub fn replaced_by(&self, id: &str) -> Vec<String> {
        let Some(me) = self.find(id) else { return Vec::new() };
        self.list().iter().filter(|o| o.device_id != id && o.paired_at <= me.paired_at && me.same_phone(o)).map(|o| o.device_id.clone()).collect()
    }
}
