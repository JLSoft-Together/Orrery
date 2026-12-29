use crate::wire::PreviewOutcome;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsEnvCheck {
    pub ok: bool,
    pub root: String,
    pub template: Value,
    pub files: Vec<Value>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsEnvValue {
    pub ok: bool,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsI18nScan {
    pub ok: bool,
    pub root: String,
    pub sets: Vec<Value>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScriptItem {
    pub name: String,
    pub run: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScriptGroup {
    pub source: String,
    pub file: Option<String>,
    pub items: Vec<ToolsScriptItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScripts {
    pub dir: String,
    pub groups: Vec<ToolsScriptGroup>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsFormatted {
    pub ok: bool,
    pub text: String,
    pub tool: String,
    pub local: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsCheckDone {
    pub ok: bool,
    pub code: Option<i64>,
    pub ms: u64,
    pub errors: Vec<Value>,
    pub errors_truncated: bool,
    pub tail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsPermRead {
    pub ok: bool,
    pub root: String,
    pub asks: Value,
    pub shared: Value,
    pub local: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsCtxSources {
    pub ok: bool,
    pub cwd: String,
    pub home: String,
    pub files: Value,
    pub mcp: Value,
    pub plugins: Value,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsMemoryDoctor {
    pub ok: bool,
    pub cwd: String,
    pub home: String,
    pub memory_dir: String,
    pub files: u64,
    pub findings: Vec<Value>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsRulesAdded {
    pub ok: bool,
    pub added: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsReplaced {
    pub ok: bool,
    pub results: Vec<Value>,
    pub files: u64,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsHttpDone {
    pub ok: bool,
    pub status: u64,
    pub status_text: String,
    pub headers: Vec<Vec<String>>,
    pub body: String,
    pub binary: bool,
    pub truncated: bool,
    pub size: u64,
    pub time_ms: u64,
    pub url: String,
}

pub type EnvCheckResp = PreviewOutcome<ToolsEnvCheck>;
pub type EnvValueResp = PreviewOutcome<ToolsEnvValue>;
pub type I18nScanResp = PreviewOutcome<ToolsI18nScan>;
pub type FormatResp = PreviewOutcome<ToolsFormatted>;
pub type CheckRunResp = PreviewOutcome<ToolsCheckDone>;
pub type PermReadResp = PreviewOutcome<ToolsPermRead>;
pub type CtxSourcesResp = PreviewOutcome<ToolsCtxSources>;
pub type MemoryDoctorResp = PreviewOutcome<ToolsMemoryDoctor>;
pub type RulesAddedResp = PreviewOutcome<ToolsRulesAdded>;
pub type ReplaceResp = PreviewOutcome<ToolsReplaced>;
pub type HttpSendResp = PreviewOutcome<ToolsHttpDone>;
