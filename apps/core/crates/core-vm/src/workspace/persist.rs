use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::layout::{is_layout, leaf};
use super::model::{PaneKind, Tab};
use super::num::write_opt_f64;

pub const STORAGE_KEY: &str = "ccm.workspace.panes";
pub const RECENT_KEY: &str = "ccm.workspace.recent";
pub const PRESET_KEY: &str = "ccm.workspace.preset";
pub const LAST_KEY: &str = "ccm.workspace.last";
pub const PERSIST_MS: u64 = 400;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SavedPane {
    pub key: String,
    pub preset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minted_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untouched_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ran_command: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PaneKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub line: Option<f64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedWorkspace {
    pub panes: Vec<SavedPane>,
    pub tabs: Vec<Tab>,
    pub active: Option<String>,
}

fn tab_of(v: &Value) -> Option<Tab> {
    if !v.get("root").is_some_and(is_layout) {
        return None;
    }
    serde_json::from_value(v.clone()).ok()
}

pub fn parse_saved(text: &str) -> SavedWorkspace {
    let Ok(raw) = serde_json::from_str::<Value>(text) else { return SavedWorkspace::default() };
    let pane_of = |v: &Value| serde_json::from_value::<SavedPane>(v.clone()).ok().filter(|p| !p.key.is_empty());
    match raw {
        Value::Array(list) => {
            let panes: Vec<SavedPane> = list.iter().filter_map(pane_of).collect();
            let tabs = panes.iter().map(|p| Tab { key: format!("t{}", p.key), root: leaf(&p.key), focus: p.key.clone(), project: None, name: None, folded: None, zoom: None }).collect();
            SavedWorkspace { panes, tabs, active: None }
        }
        Value::Object(o) => SavedWorkspace {
            panes: o.get("panes").and_then(Value::as_array).map(|a| a.iter().filter_map(pane_of).collect()).unwrap_or_default(),
            tabs: o.get("tabs").and_then(Value::as_array).map(|a| a.iter().filter_map(tab_of).collect()).unwrap_or_default(),
            active: o.get("active").and_then(Value::as_str).map(str::to_string),
        },
        _ => SavedWorkspace::default(),
    }
}

pub fn write_saved(w: &SavedWorkspace) -> String {
    serde_json::to_string(w).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LastPane {
    pub key: String,
    pub preset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PaneKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub line: Option<f64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LastWorkspace {
    pub at: String,
    pub panes: Vec<LastPane>,
    pub tabs: Vec<Tab>,
}
