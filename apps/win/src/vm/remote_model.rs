use super::channels::{bool_of, list_of, num_of, str_of};
use super::status::Status;
use serde_json::{Value, json};

pub const STATUS: &str = "ccm:remote-status";
pub const GUARD: &str = "ccm:remote-guard";
pub const ROLE: &str = "ccm:remote-device-role";
pub const REVOKE: &str = "ccm:remote-revoke";
pub const REVOKE_ALL: &str = "ccm:remote-revoke-all";
pub const LOG_MAX: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    View,
    Chat,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleChange {
    Same,
    Lower,
    Raise,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::View, Role::Chat, Role::Full];

    pub fn parse(raw: &str) -> Role {
        match raw {
            "view" => Role::View,
            "chat" => Role::Chat,
            "full" => Role::Full,
            _ => Role::View,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Role::View => "view",
            Role::Chat => "chat",
            Role::Full => "full",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Role::View => "set.remote.role.view",
            Role::Chat => "set.remote.role.chat",
            Role::Full => "set.remote.role.full",
        }
    }
}

pub fn role_change(from: Role, to: Role) -> RoleChange {
    match to.cmp(&from) {
        std::cmp::Ordering::Equal => RoleChange::Same,
        std::cmp::Ordering::Less => RoleChange::Lower,
        std::cmp::Ordering::Greater => RoleChange::Raise,
    }
}

pub fn role_args(id: &str, role: Role) -> Vec<Value> {
    vec![json!({ "deviceId": id, "role": role.id() })]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Phone {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub role: Role,
    pub connected: bool,
    pub push: String,
    pub push_on: bool,
    pub push_content: bool,
    pub push_content_ready: bool,
    pub push_content_phone: bool,
    pub push_content_blocked: bool,
    pub model: Option<String>,
    pub revoking: bool,
}

pub fn phones(status: &Value) -> Vec<Phone> {
    list_of(status, "devices")
        .iter()
        .filter_map(|d| {
            let id = str_of(d, "deviceId").filter(|s| !s.is_empty())?.to_owned();
            let name = str_of(d, "alias").filter(|s| !s.is_empty()).or_else(|| str_of(d, "name")).unwrap_or(&id).to_owned();
            Some(Phone {
                name,
                platform: str_of(d, "platform").unwrap_or("").to_owned(),
                role: Role::parse(str_of(d, "role").unwrap_or("full")),
                connected: str_of(d, "state") == Some("connected"),
                push: str_of(d, "push").unwrap_or("none").to_owned(),
                push_on: d.get("pushOn").and_then(Value::as_bool).unwrap_or(true),
                push_content: d.get("pushContent").and_then(Value::as_bool).unwrap_or(true),
                push_content_ready: d.get("pushContentReady").and_then(Value::as_bool).unwrap_or(true),
                push_content_phone: d.get("pushContentPhone").or_else(|| d.get("pushContent")).and_then(Value::as_bool).unwrap_or(true),
                push_content_blocked: d.get("pushContentBlocked").and_then(Value::as_bool).unwrap_or(false),
                model: str_of(d, "model").filter(|m| !m.is_empty()).map(str::to_owned),
                revoking: bool_of(d, "revoking"),
                id,
            })
        })
        .collect()
}

pub fn rev_of(status: &Value, key: &str) -> Option<u64> {
    num_of(status, key).map(|n| n as u64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessResult {
    Ok,
    Closed,
    Fail,
    Blocked,
    Denied,
    Other,
}

impl AccessResult {
    pub fn parse(raw: &str) -> AccessResult {
        match raw {
            "ok" => AccessResult::Ok,
            "closed" => AccessResult::Closed,
            "fail" => AccessResult::Fail,
            "blocked" => AccessResult::Blocked,
            "denied" => AccessResult::Denied,
            _ => AccessResult::Other,
        }
    }

    pub fn status(self) -> Status {
        match self {
            AccessResult::Ok => Status::Done,
            AccessResult::Closed => Status::Idle,
            AccessResult::Fail | AccessResult::Blocked => Status::Error,
            AccessResult::Denied => Status::Waiting,
            AccessResult::Other => Status::Unknown,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            AccessResult::Ok => "remote.log.result.ok",
            AccessResult::Closed => "remote.log.result.closed",
            AccessResult::Fail => "remote.log.result.fail",
            AccessResult::Blocked => "remote.log.result.blocked",
            AccessResult::Denied => "remote.log.result.denied",
            AccessResult::Other => "remote.log.result.other",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccessRow {
    pub at: u64,
    pub ip: String,
    pub via: String,
    pub country: Option<String>,
    pub device: Option<String>,
    pub dev: Option<String>,
    pub result: AccessResult,
    pub why: String,
    pub n: u64,
}

impl AccessRow {
    pub fn who(&self) -> &str {
        self.device.as_deref().or(self.dev.as_deref()).unwrap_or(&self.ip)
    }

    pub fn not_me_args(&self) -> Option<Vec<Value>> {
        let mut arg = json!({ "op": "not-me" });
        if let Some(d) = &self.dev {
            arg["device"] = json!(d);
        }
        if !self.ip.is_empty() && self.ip.len() <= 64 {
            arg["ip"] = json!(self.ip);
        }
        (arg.get("device").is_some() || arg.get("ip").is_some()).then(|| vec![arg])
    }
}

fn opt_str(v: &Value, key: &str) -> Option<String> {
    str_of(v, key).filter(|s| !s.is_empty()).map(str::to_owned)
}

pub fn access_rows(guard: &Value, max: usize) -> Vec<AccessRow> {
    let state = guard.get("state").unwrap_or(guard);
    let mut rows: Vec<AccessRow> = list_of(state, "log")
        .iter()
        .filter_map(|r| {
            Some(AccessRow {
                at: num_of(r, "at")? as u64,
                ip: str_of(r, "ip").unwrap_or("").to_owned(),
                via: str_of(r, "via").unwrap_or("").to_owned(),
                country: opt_str(r, "country"),
                device: opt_str(r, "device"),
                dev: opt_str(r, "dev"),
                result: AccessResult::parse(str_of(r, "result").unwrap_or("")),
                why: str_of(r, "why").unwrap_or("").to_owned(),
                n: num_of(r, "n").map_or(1, |n| n.max(1.0) as u64),
            })
        })
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.at));
    rows.truncate(max);
    rows
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub key: String,
    pub source: String,
    pub why: String,
    pub count: u64,
    pub until: Option<u64>,
}

pub fn blocks(guard: &Value) -> Vec<Block> {
    let state = guard.get("state").unwrap_or(guard);
    list_of(state, "blocked")
        .iter()
        .filter_map(|b| {
            Some(Block {
                key: str_of(b, "key").filter(|k| !k.is_empty())?.to_owned(),
                source: str_of(b, "source").unwrap_or("").to_owned(),
                why: str_of(b, "why").unwrap_or("").to_owned(),
                count: num_of(b, "count").unwrap_or(0.0) as u64,
                until: num_of(b, "until").map(|u| u as u64),
            })
        })
        .collect()
}

pub fn guard_get() -> Vec<Value> {
    vec![json!({ "op": "get" })]
}

pub fn unblock_args(key: &str) -> Vec<Value> {
    vec![json!({ "op": "unblock", "key": key })]
}

pub fn age(now: u64, at: u64) -> (&'static str, u64) {
    let s = now.saturating_sub(at);
    match s {
        0..60 => ("remote.ago.now", 0),
        60..3600 => ("remote.ago.min", s / 60),
        3600..86_400 => ("remote.ago.hour", s / 3600),
        _ => ("remote.ago.day", s / 86_400),
    }
}

pub fn now_secs() -> u64 {
    jiff::Timestamp::now().as_second().max(0) as u64
}

pub const WHYS: [&str; 19] = [
    "session", "session_end", "pair", "paired", "role", "manual", "held", "install_busy", "install_pair", "code", "device", "handshake", "hello", "loopback", "pair_ip", "pairing", "rate", "timeout", "guest",
];
pub const VIAS: [&str; 3] = ["lan", "relay", "manual"];

pub fn why_key(code: &str) -> String {
    if WHYS.contains(&code) { format!("remote.why.{code}") } else { "remote.why.other".to_owned() }
}

pub fn via_key(code: &str) -> String {
    if VIAS.contains(&code) { format!("remote.via.{code}") } else { "remote.via.other".to_owned() }
}

#[derive(Default)]
pub struct ReplySeq(std::collections::HashMap<&'static str, u64>);

impl ReplySeq {
    pub fn issue(&mut self, channel: &'static str) -> u64 {
        let n = self.0.entry(channel).or_insert(0);
        *n += 1;
        *n
    }

    pub fn fresh(&self, channel: &str, seq: u64) -> bool {
        self.0.get(channel).copied().unwrap_or(0) == seq
    }
}

#[cfg(test)]
#[path = "remote_model_tests.rs"]
mod tests;
