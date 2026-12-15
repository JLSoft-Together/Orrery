use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const BUILDING: [&str; 5] = ["before-launch", "building", "installing", "launching", "starting"];
pub const RUN_LIVE_STATES: [&str; 8] = ["before-launch", "building", "installing", "launching", "starting", "running", "reloading", "stopping"];

pub fn is_run_live(state: &str) -> bool {
    RUN_LIVE_STATES.contains(&state)
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunSession {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub cwd: String,
    pub mode: Option<String>,
    pub state: String,
    pub started_at: f64,
    pub app_id: Option<String>,
    pub apk: Option<Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaneRef {
    pub kind: Option<String>,
    pub preset: String,
    pub agent: Option<String>,
    pub state: String,
    pub cwd: Option<String>,
    pub focused_at: Option<f64>,
}

impl PaneRef {
    pub fn is_term(&self) -> bool {
        self.kind.as_deref().is_none_or(|k| k.is_empty() || k == "term")
    }

    pub fn preset_of(&self) -> &str {
        self.agent.as_deref().unwrap_or(&self.preset)
    }

    pub(super) fn focus(&self) -> f64 {
        self.focused_at.unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvIssue {
    pub code: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IssueKey {
    pub key: String,
    pub params: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BuildError {
    pub file: String,
    pub line: f64,
    pub col: f64,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct EnvRow {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigIssue {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AndroidModule {
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub launcher: bool,
    pub guessed: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FlutterProject {
    pub dir: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub entrypoints: Vec<String>,
    pub flavors: Vec<String>,
    pub example: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AndroidProject {
    pub dir: String,
    pub framework: String,
    pub status: String,
    pub modules: Vec<AndroidModule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RunProject {
    Flutter(FlutterProject),
    Android(AndroidProject),
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FlutterTemplate {
    pub mode: Option<String>,
    pub flavor: Option<String>,
    pub args: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AndroidTemplate {
    pub variant: Option<String>,
    pub args: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RunTemplates {
    pub flutter: Option<FlutterTemplate>,
    pub android: Option<AndroidTemplate>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RunDevice {
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectMark {
    pub kind: String,
    pub label: String,
    pub unsure: bool,
    pub reason: Option<String>,
    pub runnable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunStep {
    pub n: usize,
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConfigChanges {
    pub save: Vec<Value>,
    pub remove: Vec<String>,
}
