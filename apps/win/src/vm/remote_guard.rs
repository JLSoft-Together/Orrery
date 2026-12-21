use super::channels::{list_of, num_of, str_of};
use super::status::Status;
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const RULES_MAX: usize = 32;
pub const ALIAS_MAX: usize = 40;
pub const PUSH_FILE_MAX: u64 = 100 * 1024;
pub const MIN_V4: u8 = 8;
pub const MIN_V6: u8 = 16;
pub const BLOCK_TTLS: [Option<u64>; 4] = [Some(3600), Some(86_400), Some(604_800), None];
pub const RENAME: &str = "ccm:remote-device-rename";
pub const CHECK: &str = "ccm:remote-check";
pub const AWAKE: &str = "ccm:remote-keep-awake";
pub const PUSH_SETUP: &str = "ccm:remote-push-setup";
pub const PUSH_REMOVE: &str = "ccm:remote-push-remove";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CidrError {
    Empty,
    Invalid,
    TooWide,
    Duplicate,
    Full,
}

impl CidrError {
    pub fn key(self) -> &'static str {
        match self {
            CidrError::Empty => "remote.cidr.empty",
            CidrError::Invalid => "remote.cidr.invalid",
            CidrError::TooWide => "remote.cidr.tooWide",
            CidrError::Duplicate => "remote.cidr.duplicate",
            CidrError::Full => "remote.cidr.full",
        }
    }
}

fn norm(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        v4 => v4,
    }
}

fn masked(ip: IpAddr, bits: u8) -> IpAddr {
    match ip {
        IpAddr::V4(v4) => {
            let mask = if bits == 0 { 0 } else { u32::MAX << (32 - u32::from(bits)) };
            IpAddr::V4(Ipv4Addr::from(u32::from(v4) & mask))
        }
        IpAddr::V6(v6) => {
            let mask = if bits == 0 { 0 } else { u128::MAX << (128 - u32::from(bits)) };
            IpAddr::V6(Ipv6Addr::from(u128::from(v6) & mask))
        }
    }
}

pub fn cidr(raw: &str) -> Result<String, CidrError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(CidrError::Empty);
    }
    let (addr, bits) = match text.split_once('/') {
        Some((a, b)) => (a, Some(b)),
        None => (text, None),
    };
    let ip = norm(addr.parse::<IpAddr>().map_err(|_| CidrError::Invalid)?);
    let width = if ip.is_ipv4() { 32 } else { 128 };
    let bits = match bits {
        Some(b) if !b.is_empty() && b.len() <= 3 && b.bytes().all(|c| c.is_ascii_digit()) => b.parse::<u8>().map_err(|_| CidrError::Invalid)?,
        Some(_) => return Err(CidrError::Invalid),
        None => width,
    };
    if bits > width {
        return Err(CidrError::Invalid);
    }
    if bits < if ip.is_ipv4() { MIN_V4 } else { MIN_V6 } {
        return Err(CidrError::TooWide);
    }
    let net = masked(ip, bits);
    Ok(if bits == width { net.to_string() } else { format!("{net}/{bits}") })
}

pub fn trusted(guard: &Value) -> Vec<String> {
    let state = guard.get("state").unwrap_or(guard);
    list_of(state, "trusted").iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub fn trust_add(current: &[String], raw: &str) -> Result<(String, Vec<Value>), CidrError> {
    let c = cidr(raw)?;
    if current.contains(&c) {
        return Err(CidrError::Duplicate);
    }
    if current.len() >= RULES_MAX {
        return Err(CidrError::Full);
    }
    let args = vec![json!({ "op": "trust-add", "cidr": c })];
    Ok((c, args))
}

pub fn trust_remove(key: &str) -> Vec<Value> {
    vec![json!({ "op": "trust-remove", "cidr": key })]
}

pub fn block_args(raw: &str, ttl: Option<u64>) -> Result<(String, Vec<Value>), CidrError> {
    let c = cidr(raw)?;
    let args = vec![json!({ "op": "block", "cidr": c, "ttl": ttl })];
    Ok((c, args))
}

pub fn ttl_key(ttl: Option<u64>) -> &'static str {
    match ttl {
        Some(3600) => "remote.block.ttl.hour",
        Some(86_400) => "remote.block.ttl.day",
        Some(604_800) => "remote.block.ttl.week",
        _ => "remote.block.ttl.forever",
    }
}

pub fn alias(raw: &str) -> String {
    let kept: String = raw.chars().filter(|c| !c.is_control()).collect();
    kept.trim().chars().take(ALIAS_MAX).collect::<String>().trim().to_owned()
}

pub fn rename_args(id: &str, raw: &str) -> Vec<Value> {
    vec![json!({ "deviceId": id, "name": alias(raw) })]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub status: Status,
    pub key: &'static str,
    pub ms: Option<u64>,
    pub code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub lan: Probe,
    pub relay: Probe,
    pub push: Probe,
}

fn ms_of(v: &Value) -> Option<u64> {
    num_of(v, "ms").map(|m| m.max(0.0) as u64)
}

fn lan_probe(v: &Value) -> Probe {
    let ms = ms_of(v);
    match (v.get("ok").and_then(Value::as_bool).unwrap_or(false), ms) {
        (true, Some(_)) => Probe { status: Status::Done, key: "remote.check.ok", ms, code: None },
        (true, None) => Probe { status: Status::Error, key: "remote.check.noReply", ms: None, code: None },
        (false, _) => Probe { status: Status::Idle, key: "remote.check.notLinked", ms: None, code: None },
    }
}

fn relay_probe(v: &Value) -> Probe {
    let ms = ms_of(v);
    match (str_of(v, "state").unwrap_or("off"), ms) {
        ("off", _) => Probe { status: Status::Idle, key: "remote.check.off", ms: None, code: None },
        ("online", Some(_)) => Probe { status: Status::Done, key: "remote.check.ok", ms, code: None },
        ("online", None) => Probe { status: Status::Error, key: "remote.check.noReply", ms: None, code: None },
        ("connecting", _) => Probe { status: Status::Waiting, key: "remote.check.connecting", ms: None, code: None },
        _ => Probe { status: Status::Error, key: "remote.check.error", ms: None, code: None },
    }
}

fn push_probe(v: &Value) -> Probe {
    if v.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        return Probe { status: Status::Done, key: "remote.check.sent", ms: None, code: None };
    }
    match str_of(v, "error").unwrap_or("failed") {
        "none" => Probe { status: Status::Idle, key: "remote.check.pushNone", ms: None, code: None },
        "rate" => Probe { status: Status::Waiting, key: "remote.check.rate", ms: None, code: None },
        other => Probe { status: Status::Error, key: "remote.check.error", ms: None, code: Some(other.chars().take(40).collect()) },
    }
}

pub fn parse_check(v: &Value) -> Option<Check> {
    let o = v.as_object()?;
    let none = Value::Null;
    Some(Check {
        lan: lan_probe(o.get("lan").unwrap_or(&none)),
        relay: relay_probe(o.get("relay").unwrap_or(&none)),
        push: push_probe(o.get("push").unwrap_or(&none)),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushFileError {
    Missing,
    TooBig,
    NotJson,
}

impl PushFileError {
    pub fn code(self) -> &'static str {
        match self {
            PushFileError::Missing => "file_missing",
            PushFileError::TooBig => "file_too_big",
            PushFileError::NotJson => "bad_json",
        }
    }
}

pub fn read_push_file(path: &std::path::Path) -> Result<String, PushFileError> {
    let meta = std::fs::metadata(path).map_err(|_| PushFileError::Missing)?;
    if !meta.is_file() {
        return Err(PushFileError::Missing);
    }
    if meta.len() > PUSH_FILE_MAX {
        return Err(PushFileError::TooBig);
    }
    let text = std::fs::read_to_string(path).map_err(|_| PushFileError::NotJson)?;
    if text.len() as u64 > PUSH_FILE_MAX {
        return Err(PushFileError::TooBig);
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(_)) => Ok(text),
        _ => Err(PushFileError::NotJson),
    }
}

pub fn push_setup_args(google_services: String, service_account: String) -> Vec<Value> {
    vec![json!({ "googleServices": google_services, "serviceAccount": service_account })]
}

pub fn push_files(gs: &std::path::Path, sa: &std::path::Path) -> Result<Vec<Value>, PushFileError> {
    let g = read_push_file(gs)?;
    let s = read_push_file(sa)?;
    Ok(push_setup_args(g, s))
}

#[cfg(test)]
#[path = "remote_guard_tests.rs"]
mod tests;
