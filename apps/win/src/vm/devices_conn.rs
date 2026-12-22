use super::channels::{bool_of, str_of};
use super::devices::{AdbDevice, DevResult, parse_dev_result};
use serde_json::Value;

pub const ALIAS_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    ToWifi,
    Disconnect,
    Reconnect,
    Forget,
}

impl RowAction {
    pub fn channel(self) -> &'static str {
        match self {
            RowAction::ToWifi => "ccm:dev-to-wifi",
            RowAction::Disconnect => "ccm:dev-disconnect",
            RowAction::Reconnect => "ccm:dev-connect-many",
            RowAction::Forget => "ccm:dev-remove",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            RowAction::ToWifi => "devices.conn.toWifi",
            RowAction::Disconnect => "devices.conn.disconnect",
            RowAction::Reconnect => "devices.conn.reconnect",
            RowAction::Forget => "devices.conn.forget",
        }
    }
}

pub fn row_actions(d: &AdbDevice) -> Vec<RowAction> {
    match (d.online, d.transport.as_str()) {
        (false, "wifi") => vec![RowAction::Reconnect, RowAction::Forget],
        (false, _) => vec![RowAction::Forget],
        (true, "wifi") => vec![RowAction::Disconnect],
        (true, "usb") if d.state == "ready" => vec![RowAction::ToWifi],
        _ => Vec::new(),
    }
}

pub fn remembered(devices: &[AdbDevice]) -> Vec<String> {
    devices.iter().filter(|d| !d.online && d.transport == "wifi").map(|d| d.id.clone()).collect()
}

fn ignored(r: &DevResult) -> bool {
    r.ok || r.error.as_deref() == Some("cancelled")
}

pub fn first_failure(v: &Value) -> Option<DevResult> {
    match v.as_array() {
        Some(list) => list.iter().filter_map(|b| b.get("result")).map(parse_dev_result).find(|r| !ignored(r)),
        None if bool_of(v, "ok") || str_of(v, "error") == Some("cancelled") => None,
        None => Some(parse_dev_result(v)),
    }
}

pub fn failure_text(r: &DevResult, translate: &dyn Fn(&str) -> String, fallback: &str) -> String {
    match r.error.as_deref().filter(|e| !e.is_empty()) {
        Some(code) => conn_error_key(code).map_or_else(|| code.to_owned(), translate),
        None => r.detail.clone().unwrap_or_else(|| fallback.to_owned()),
    }
}

pub fn conn_error_key(code: &str) -> Option<&'static str> {
    Some(match code {
        "denied" => "devices.err.denied",
        "invalid" => "devices.err.invalid",
        "adb-missing" => "devices.err.adbMissing",
        "connect-failed" => "devices.err.connectFailed",
        "not-connected" => "devices.err.notConnected",
        "no-ip" => "devices.err.noIp",
        "tcpip-failed" => "devices.err.tcpipFailed",
        "timeout" => "devices.err.timeout",
        "mdns-unavailable" => "devices.err.mdns",
        "no-devices" => "devices.err.noDevices",
        "emulator-missing" => "devices.err.emulatorMissing",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dev(id: &str, transport: &str, online: bool, state: &str) -> AdbDevice {
        AdbDevice { id: id.into(), transport: transport.into(), online, state: state.into(), ..Default::default() }
    }

    #[test]
    fn actions_depend_on_transport_and_state() {
        use RowAction::*;
        assert_eq!(row_actions(&dev("a", "wifi", false, "offline")), vec![Reconnect, Forget]);
        assert_eq!(row_actions(&dev("a", "usb", false, "offline")), vec![Forget]);
        assert_eq!(row_actions(&dev("a", "wifi", true, "ready")), vec![Disconnect]);
        assert_eq!(row_actions(&dev("a", "usb", true, "ready")), vec![ToWifi]);
        assert!(row_actions(&dev("a", "usb", true, "unauthorized")).is_empty());
        assert!(row_actions(&dev("a", "emulator", true, "ready")).is_empty());
        assert_eq!(remembered(&[dev("a", "wifi", false, ""), dev("b", "wifi", true, ""), dev("c", "usb", false, "")]), vec!["a".to_owned()]);
    }

    #[test]
    fn only_real_failures_are_reported() {
        assert!(first_failure(&json!({ "ok": true })).is_none());
        assert!(first_failure(&json!({ "ok": false, "error": "cancelled" })).is_none());
        assert_eq!(first_failure(&json!({ "ok": false, "error": "no-ip" })).unwrap().error.as_deref(), Some("no-ip"));
        let batch = json!([{ "id": "a", "result": { "ok": true } }, { "id": "b", "result": { "ok": false, "error": "timeout" } }]);
        assert_eq!(first_failure(&batch).unwrap().error.as_deref(), Some("timeout"));
        assert!(first_failure(&json!([])).is_none());
        assert_eq!(conn_error_key("mdns-unavailable"), Some("devices.err.mdns"));
        assert_eq!(conn_error_key("emulator-missing"), Some("devices.err.emulatorMissing"));
        assert_eq!(conn_error_key("weird"), None);
    }
}
