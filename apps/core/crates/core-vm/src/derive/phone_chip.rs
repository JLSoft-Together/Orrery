use serde::{Deserialize, Serialize};

use crate::remote::ser_num;

pub const PHONE_ALERT_SEC: f64 = 24.0 * 3600.0;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PhoneDevice {
    pub state: String,
    pub push: Option<String>,
    pub push_on: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PhoneStatus {
    pub enabled: bool,
    pub devices: Vec<PhoneDevice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuardBlock {
    #[serde(default)]
    pub key: String,
    pub source: String,
    pub at: f64,
    #[serde(default)]
    pub until: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneTone {
    Idle,
    Live,
    Alert,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneChip {
    pub show: bool,
    pub tone: PhoneTone,
    #[serde(serialize_with = "ser_num")]
    pub connected: f64,
    #[serde(serialize_with = "ser_num")]
    pub paired: f64,
    #[serde(serialize_with = "ser_num")]
    pub push_on: f64,
    #[serde(serialize_with = "ser_num")]
    pub push_ready: f64,
    #[serde(serialize_with = "ser_num")]
    pub blocked: f64,
}

fn active(d: &PhoneDevice) -> bool {
    d.state != "revoked"
}

fn can_push(d: &PhoneDevice) -> bool {
    d.push.as_deref().is_some_and(|p| !p.is_empty() && p != "none")
}

pub fn recent_blocks(blocked: &[GuardBlock], now_sec: f64) -> Vec<&GuardBlock> {
    blocked.iter().filter(|b| b.source != "manual" && b.until.is_none_or(|u| u > now_sec) && now_sec - b.at < PHONE_ALERT_SEC).collect()
}

pub fn phone_chip(status: Option<&PhoneStatus>, blocked: &[GuardBlock], now_ms: f64) -> PhoneChip {
    let enabled = status.is_some_and(|s| s.enabled);
    let devices: Vec<&PhoneDevice> = status.map(|s| s.devices.iter().filter(|d| active(d)).collect()).unwrap_or_default();
    let ready: Vec<&&PhoneDevice> = devices.iter().filter(|d| can_push(d)).collect();
    let alerts = if enabled { recent_blocks(blocked, (now_ms / 1000.0).floor()).len() } else { 0 };
    let connected = if enabled { devices.iter().filter(|d| d.state == "connected").count() } else { 0 };
    let tone = if alerts > 0 {
        PhoneTone::Alert
    } else if connected > 0 {
        PhoneTone::Live
    } else {
        PhoneTone::Idle
    };
    PhoneChip {
        show: enabled,
        tone,
        connected: connected as f64,
        paired: devices.len() as f64,
        push_on: ready.iter().filter(|d| d.push_on != Some(false)).count() as f64,
        push_ready: ready.len() as f64,
        blocked: alerts as f64,
    }
}

pub fn push_muted(c: &PhoneChip) -> bool {
    c.push_ready > 0.0 && c.push_on == 0.0
}
