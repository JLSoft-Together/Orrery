use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::connect_flow::ConnectUsbError;

pub const USB_PAIR_WAIT_MS: u64 = 125_000;
pub const USB_REVERSE_HOST: &str = "127.0.0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AbiHint {
    Arm,
    X86,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UsbCheckReason {
    Offline,
    Unauthorized,
    Abi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsbCheck {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<UsbCheckReason>,
}

impl UsbCheck {
    fn pass() -> UsbCheck {
        UsbCheck { ok: true, reason: None }
    }

    fn fail(reason: UsbCheckReason) -> UsbCheck {
        UsbCheck { ok: false, reason: Some(reason) }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AdbProbe {
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub transport: String,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsbTarget {
    pub device: Value,
    pub check: UsbCheck,
}

pub fn abi_hint(d: &AdbProbe) -> AbiHint {
    let text = format!("{} {}", d.product.as_deref().unwrap_or(""), d.device.as_deref().unwrap_or("")).to_lowercase();
    if ["x86", "i686", "intel"].iter().any(|k| text.contains(k)) {
        AbiHint::X86
    } else if ["arm", "aarch64"].iter().any(|k| text.contains(k)) {
        AbiHint::Arm
    } else if d.transport == "emulator" {
        AbiHint::Unknown
    } else {
        AbiHint::Arm
    }
}

pub fn check_device(d: &AdbProbe) -> UsbCheck {
    if d.state == "unauthorized" {
        return UsbCheck::fail(UsbCheckReason::Unauthorized);
    }
    if !d.online || d.state != "ready" {
        return UsbCheck::fail(UsbCheckReason::Offline);
    }
    if abi_hint(d) == AbiHint::X86 {
        return UsbCheck::fail(UsbCheckReason::Abi);
    }
    UsbCheck::pass()
}

pub fn usb_targets(devices: &[Value]) -> Vec<UsbTarget> {
    let mut rows: Vec<(bool, bool, UsbTarget)> = devices
        .iter()
        .filter_map(|v| serde_json::from_value::<AdbProbe>(v.clone()).ok().map(|p| (v, p)))
        .filter(|(_, p)| p.online || p.state == "unauthorized")
        .map(|(v, p)| {
            let check = check_device(&p);
            (check.ok, p.transport == "usb", UsbTarget { device: v.clone(), check })
        })
        .collect();
    rows.sort_by_key(|(ok, usb, _)| (!*ok, !*usb));
    rows.into_iter().map(|(_, _, t)| t).collect()
}

pub fn best_usb_target(devices: &[Value]) -> Option<UsbTarget> {
    usb_targets(devices).into_iter().find(|t| t.check.ok)
}

pub fn map_install_error(error: &str) -> ConnectUsbError {
    match error {
        "restricted" => ConnectUsbError::Restricted,
        "storage" => ConnectUsbError::Storage,
        "signature" => ConnectUsbError::Signature,
        "downgrade" => ConnectUsbError::Downgrade,
        "abi" => ConnectUsbError::Abi,
        "offline" | "not-connected" | "no-devices" | "adb-missing" => ConnectUsbError::Offline,
        "unauthorized" => ConnectUsbError::Unauthorized,
        "timeout" => ConnectUsbError::Timeout,
        _ => ConnectUsbError::Other,
    }
}
