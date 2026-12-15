use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;

use crate::derive::rail::RowKind;
use crate::derive::rail_live::LiveRow;
use crate::remote::ser_num;
use crate::workspace::PaneKind;

pub const TOOLS_OPEN_KEY: &str = "ccm.next.railToolsOpen";
pub const FOOT_BESIDE_FROM: f64 = 300.0;
pub const FOOT_UNDER_FROM: f64 = 190.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FootMode {
    Beside,
    Under,
    Icon,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ToolDetail {
    Dirty,
    Files {
        #[serde(serialize_with = "ser_num")]
        n: f64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToolSplit {
    pub main: Vec<String>,
    pub tools: Vec<String>,
    #[serde(serialize_with = "ser_num")]
    pub dirty: f64,
}

pub fn foot_mode_for(width: f64, icon_rail: bool) -> FootMode {
    if icon_rail || !width.is_finite() || width <= 0.0 {
        return if icon_rail { FootMode::Icon } else { FootMode::Under };
    }
    if width >= FOOT_BESIDE_FROM {
        FootMode::Beside
    } else if width >= FOOT_UNDER_FROM {
        FootMode::Under
    } else {
        FootMode::Icon
    }
}

pub fn is_tool_row(row: &LiveRow) -> bool {
    row.src.kind == RowKind::Other && matches!(row.src.pane.kind, Some(PaneKind::Browser | PaneKind::File | PaneKind::Changes | PaneKind::Log))
}

pub fn tool_detail(row: &LiveRow) -> Option<ToolDetail> {
    let pane = &row.src.pane;
    if pane.kind == Some(PaneKind::File) && pane.dirty == Some(true) {
        return Some(ToolDetail::Dirty);
    }
    let count = pane.extra.get("count").and_then(Value::as_f64);
    match (pane.kind, count) {
        (Some(PaneKind::Changes), Some(n)) if n > 0.0 => Some(ToolDetail::Files { n }),
        _ => None,
    }
}

pub fn split_tools(keys: &[String], row_of: &dyn Fn(&str) -> Option<LiveRow>) -> ToolSplit {
    let mut out = ToolSplit { main: Vec::new(), tools: Vec::new(), dirty: 0.0 };
    for k in keys {
        match row_of(k) {
            Some(r) if is_tool_row(&r) => {
                out.tools.push(k.clone());
                if tool_detail(&r) == Some(ToolDetail::Dirty) {
                    out.dirty += 1.0;
                }
            }
            _ => out.main.push(k.clone()),
        }
    }
    out
}

pub fn parse_tools_open(raw: Option<&str>) -> BTreeSet<String> {
    let Some(Value::Array(list)) = raw.filter(|r| !r.is_empty()).and_then(|r| serde_json::from_str::<Value>(r).ok()) else {
        return BTreeSet::new();
    };
    list.iter().filter_map(|v| v.as_str().map(String::from)).collect()
}

pub fn toggle_open(open: &BTreeSet<String>, key: &str) -> BTreeSet<String> {
    let mut next = open.clone();
    if !next.remove(key) {
        next.insert(key.to_string());
    }
    next
}
