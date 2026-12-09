use crate::wire::PreviewOutcome;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsEnvCheck {
    pub ok: bool,
    pub root: String,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub template: Value,
    #[cfg_attr(test, ts(type = "Array<unknown>"))]
    pub files: Vec<Value>,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsEnvValue {
    pub ok: bool,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub value: Value,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsI18nScan {
    pub ok: bool,
    pub root: String,
    #[cfg_attr(test, ts(type = "Array<unknown>"))]
    pub sets: Vec<Value>,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScriptItem {
    pub name: String,
    pub run: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub detail: Option<String>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScriptGroup {
    pub source: String,
    #[cfg_attr(test, ts(type = "string | null"))]
    pub file: Option<String>,
    pub items: Vec<ToolsScriptItem>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsScripts {
    pub dir: String,
    pub groups: Vec<ToolsScriptGroup>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsFormatted {
    pub ok: bool,
    pub text: String,
    pub tool: String,
    pub local: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsCheckDone {
    pub ok: bool,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub code: Option<i64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: u64,
    #[cfg_attr(test, ts(type = "Array<unknown>"))]
    pub errors: Vec<Value>,
    pub errors_truncated: bool,
    pub tail: String,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsPermRead {
    pub ok: bool,
    pub root: String,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub asks: Value,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub shared: Value,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub local: Value,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsCtxSources {
    pub ok: bool,
    pub cwd: String,
    pub home: String,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub files: Value,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub mcp: Value,
    #[cfg_attr(test, ts(type = "unknown"))]
    pub plugins: Value,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsMemoryDoctor {
    pub ok: bool,
    pub cwd: String,
    pub home: String,
    pub memory_dir: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub files: u64,
    #[cfg_attr(test, ts(type = "Array<unknown>"))]
    pub findings: Vec<Value>,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsRulesAdded {
    pub ok: bool,
    pub added: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub scope: Option<String>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolsReplaced {
    pub ok: bool,
    #[cfg_attr(test, ts(type = "Array<unknown>"))]
    pub results: Vec<Value>,
    #[cfg_attr(test, ts(type = "number"))]
    pub files: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub count: u64,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsHttpDone {
    pub ok: bool,
    #[cfg_attr(test, ts(type = "number"))]
    pub status: u64,
    pub status_text: String,
    pub headers: Vec<Vec<String>>,
    pub body: String,
    pub binary: bool,
    pub truncated: bool,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
    #[cfg_attr(test, ts(type = "number"))]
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
