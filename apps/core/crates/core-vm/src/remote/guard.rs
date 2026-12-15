use serde::Serialize;
use serde_json::Value;

use super::field;
use crate::js::{js_space, js_trim};

pub const GUARD_TTLS: [Option<u64>; 5] = [Some(3600), Some(86_400), Some(7 * 86_400), Some(30 * 86_400), None];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GuardState {
    pub blocked: Vec<Value>,
    pub trusted: Vec<String>,
    pub log: Vec<Value>,
    pub rev: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotMeOp {
    pub op: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
}

pub fn empty_guard() -> GuardState {
    GuardState { blocked: Vec::new(), trusted: Vec::new(), log: Vec::new(), rev: 0 }
}

fn digits(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

fn dotted_quad(addr: &str) -> bool {
    let parts: Vec<&str> = addr.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| digits(p, 1, 3))
}

pub fn looks_like_rule(text: &str) -> bool {
    let t = js_trim(text);
    let (addr, bits) = match t.split_once('/') {
        Some((a, b)) => (a, Some(b)),
        None => (t, None),
    };
    let charset = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.');
    if !charset(addr) || !(2..=45).contains(&addr.len()) {
        return false;
    }
    if bits.is_some_and(|b| !digits(b, 1, 3)) {
        return false;
    }
    let v6 = addr.contains(':');
    if !v6 && !dotted_quad(addr) {
        return false;
    }
    match bits {
        None => true,
        Some(b) => {
            let n: u32 = b.parse().unwrap_or(0);
            if v6 {
                (16..=128).contains(&n)
            } else {
                (8..=32).contains(&n)
            }
        }
    }
}

fn is_loopback(ip: &str) -> bool {
    ip.starts_with("127.") || ip == "::1" || ip == "0.0.0.0" || ip == "::"
}

pub fn not_me_op(line: &Value) -> Option<NotMeOp> {
    let text = |k: &str| field(line, k).and_then(Value::as_str);
    let ip_raw = text("ip").unwrap_or("");
    let ip = (looks_like_rule(ip_raw) && !ip_raw.contains('/') && !is_loopback(ip_raw)).then(|| ip_raw.to_string());
    let device = text("dev").filter(|d| !d.is_empty()).map(String::from);
    if device.is_none() && ip.is_none() {
        return None;
    }
    Some(NotMeOp { op: "not-me", device, ip })
}

pub fn split_rules(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for piece in text.split(|c: char| js_space(c) || c == ',' || c == ';') {
        let t = js_trim(piece);
        if !t.is_empty() && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}
