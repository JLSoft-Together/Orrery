use serde::Serialize;
use serde_json::Value;

use super::{field, ser_num, truthy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SendPaneError {
    Off,
    Invalid,
    NotFound,
    None,
    Limit,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SendPaneResult {
    Sent {
        ok: bool,
        #[serde(serialize_with = "ser_num")]
        sent: f64,
    },
    Failed {
        ok: bool,
        error: SendPaneError,
    },
}

fn unavailable() -> SendPaneResult {
    SendPaneResult::Failed { ok: false, error: SendPaneError::Unavailable }
}

pub fn parse_send_pane(raw: &Value) -> SendPaneResult {
    if !matches!(raw, Value::Object(_) | Value::Array(_)) {
        return unavailable();
    }
    if field(raw, "ok") == Some(&Value::Bool(true)) {
        let sent = field(raw, "sent").and_then(Value::as_f64).filter(|n| n.is_finite() && *n >= 0.0).map_or(0.0, f64::floor);
        return SendPaneResult::Sent { ok: true, sent };
    }
    let error = match field(raw, "error").and_then(Value::as_str) {
        Some("off") => SendPaneError::Off,
        Some("invalid") => SendPaneError::Invalid,
        Some("notFound") => SendPaneError::NotFound,
        Some("none") => SendPaneError::None,
        Some("limit") => SendPaneError::Limit,
        _ => SendPaneError::Unavailable,
    };
    SendPaneResult::Failed { ok: false, error }
}

pub fn has_push_phone(devices: &[Value]) -> bool {
    devices.iter().any(|d| {
        let channel = matches!(field(d, "push").and_then(Value::as_str), Some("fcm" | "web"));
        channel && field(d, "pushOn") != Some(&Value::Bool(false)) && !truthy(field(d, "revoking"))
    })
}
