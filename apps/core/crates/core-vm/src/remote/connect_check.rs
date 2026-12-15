use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{field, is_obj, ser_opt_num};

pub const CHECK_RETRY_MS: u64 = 1_200;
pub const CHECK_TRIES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckRelayState {
    Off,
    Connecting,
    Online,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckKey {
    Lan,
    Relay,
    Push,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckTone {
    Ok,
    Warn,
    Muted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckCode {
    Ok,
    Down,
    None,
    Error,
    Connecting,
    Rate,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckLan {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckRelay {
    pub state: CheckRelayState,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckPush {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckReply {
    pub lan: CheckLan,
    pub relay: CheckRelay,
    pub push: CheckPush,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckLine {
    pub key: CheckKey,
    pub tone: CheckTone,
    pub code: CheckCode,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckSummary {
    pub lines: Vec<CheckLine>,
    pub warn: bool,
}

fn ms(v: Option<&Value>) -> Option<f64> {
    let x = v?.as_f64()?;
    (x.is_finite() && x >= 0.0).then(|| (x + 0.5).floor())
}

fn relay_state(v: Option<&Value>) -> CheckRelayState {
    match v.and_then(Value::as_str) {
        Some("off") => CheckRelayState::Off,
        Some("connecting") => CheckRelayState::Connecting,
        Some("online") => CheckRelayState::Online,
        _ => CheckRelayState::Error,
    }
}

pub fn parse_check(v: &Value) -> Option<CheckReply> {
    let (lan, relay, push) = (field(v, "lan")?, field(v, "relay")?, field(v, "push")?);
    if !is_obj(lan) || !is_obj(relay) || !is_obj(push) {
        return None;
    }
    Some(CheckReply {
        lan: CheckLan { ok: field(lan, "ok") == Some(&Value::Bool(true)), ms: ms(field(lan, "ms")) },
        relay: CheckRelay { state: relay_state(field(relay, "state")), ms: ms(field(relay, "ms")) },
        push: CheckPush { ok: field(push, "ok") == Some(&Value::Bool(true)), error: field(push, "error").and_then(Value::as_str).map(String::from) },
    })
}

fn line(key: CheckKey, tone: CheckTone, code: CheckCode, ms: Option<f64>) -> CheckLine {
    CheckLine { key, tone, code, ms }
}

pub fn summarize_check(r: &CheckReply) -> CheckSummary {
    let lan = if r.lan.ok { line(CheckKey::Lan, CheckTone::Ok, CheckCode::Ok, r.lan.ms) } else { line(CheckKey::Lan, CheckTone::Warn, CheckCode::Down, None) };
    let relay = match r.relay.state {
        CheckRelayState::Online => line(CheckKey::Relay, CheckTone::Ok, CheckCode::Ok, r.relay.ms),
        CheckRelayState::Off => line(CheckKey::Relay, CheckTone::Warn, CheckCode::None, None),
        CheckRelayState::Connecting => line(CheckKey::Relay, CheckTone::Warn, CheckCode::Connecting, None),
        CheckRelayState::Error => line(CheckKey::Relay, CheckTone::Warn, CheckCode::Error, None),
    };
    let push = if r.push.ok {
        line(CheckKey::Push, CheckTone::Ok, CheckCode::Ok, None)
    } else {
        match r.push.error.as_deref() {
            Some("rate") => line(CheckKey::Push, CheckTone::Muted, CheckCode::Rate, None),
            Some("none") => line(CheckKey::Push, CheckTone::Warn, CheckCode::None, None),
            _ => line(CheckKey::Push, CheckTone::Warn, CheckCode::Failed, None),
        }
    };
    let lines = vec![lan, relay, push];
    let warn = lines.iter().any(|l| l.tone == CheckTone::Warn);
    CheckSummary { lines, warn }
}

pub fn run_check(mut check: impl FnMut() -> Option<Value>, mut sleep: impl FnMut(u64), aborted: impl Fn() -> bool) -> Option<CheckSummary> {
    for i in 0..CHECK_TRIES {
        if aborted() {
            return None;
        }
        if let Some(reply) = check().as_ref().and_then(parse_check) {
            return Some(summarize_check(&reply));
        }
        if i < CHECK_TRIES - 1 {
            sleep(CHECK_RETRY_MS);
        }
    }
    None
}

pub fn unknown_check() -> CheckSummary {
    let lines = [CheckKey::Lan, CheckKey::Relay, CheckKey::Push].into_iter().map(|key| line(key, CheckTone::Muted, CheckCode::Failed, None)).collect();
    CheckSummary { lines, warn: true }
}

pub fn is_unknown_check(s: &CheckSummary) -> bool {
    s.lines.iter().all(|l| l.tone == CheckTone::Muted && l.code == CheckCode::Failed)
}

#[cfg(test)]
mod tests;
