use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::merge::{AdbDevice, AvdInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AvdRowState {
    Running,
    Starting,
    Stopped,
}

pub fn emulator_key(devices: &[AdbDevice]) -> String {
    let mut ids: Vec<&str> = devices.iter().filter(|d| d.online && d.transport == "emulator").map(|d| d.id.as_str()).collect();
    ids.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    ids.join(",")
}

pub fn avd_details(a: &AvdInfo, api_label: &dyn Fn(i64) -> String) -> String {
    let parts = [a.api.map(api_label), a.abi.clone(), a.device.clone()];
    parts.into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

pub fn avd_state(a: &AvdInfo, starting: &BTreeSet<String>) -> AvdRowState {
    if a.serial.as_deref().is_some_and(|s| !s.is_empty()) {
        AvdRowState::Running
    } else if starting.contains(&a.name) {
        AvdRowState::Starting
    } else {
        AvdRowState::Stopped
    }
}
