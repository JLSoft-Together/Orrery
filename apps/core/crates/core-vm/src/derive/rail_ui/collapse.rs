use serde::Deserialize;

use crate::derive::rail_mode::RailMode;

pub const RAIL_COLLAPSED_KEY: &str = "ccm.next.railCollapsed";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyEvent {
    #[serde(rename = "type")]
    pub kind: String,
    pub code: String,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub is_composing: bool,
}

pub fn parse_rail_collapsed(raw: Option<&str>) -> bool {
    raw == Some("1")
}

pub fn effective_rail_mode(base: RailMode, collapsed: bool) -> RailMode {
    if base == RailMode::Full && collapsed {
        RailMode::Icon
    } else {
        base
    }
}

pub fn can_collapse_rail(base: RailMode) -> bool {
    base == RailMode::Full
}

pub fn is_rail_toggle_key(e: &KeyEvent, mac: bool) -> bool {
    if e.kind != "keydown" || e.is_composing || e.code != "KeyB" || !e.shift_key || e.alt_key {
        return false;
    }
    if mac {
        e.meta_key && !e.ctrl_key
    } else {
        e.ctrl_key && !e.meta_key
    }
}
