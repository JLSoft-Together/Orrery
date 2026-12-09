use crate::git::fwd::dto;
use std::collections::BTreeMap;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct EnvIssue {
        pub code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum RunResult {
        Failed(RunFailure),
        Done(RunDone),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunFailure {
        pub ok: bool,
        pub error: EnvIssue,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunDone {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub session_id: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunSettings {
        pub flutter_sdk: Option<String>,
        pub android_sdk: Option<String>,
        pub jdk: Option<String>,
        pub flutter_sdk_projects: BTreeMap<String, String>,
        pub layout_auto_compile: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FlutterTemplate {
        pub mode: String,
        pub flavor: String,
        pub args: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AndroidTemplate {
        pub variant: String,
        pub args: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunTemplates {
        pub flutter: FlutterTemplate,
        pub android: AndroidTemplate,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunConfigBase {
        pub id: String,
        pub name: String,
        pub cwd: String,
        pub shared: bool,
        pub env: BTreeMap<String, String>,
        pub before_launch: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FlutterRunConfig {
        #[serde(flatten)]
        pub base: RunConfigBase,
        pub entrypoint: String,
        pub device: String,
        pub mode: String,
        pub flavor: String,
        pub args: String,
        pub attach_args: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AndroidRunConfig {
        #[serde(flatten)]
        pub base: RunConfigBase,
        pub module: String,
        pub variant: String,
        pub device: String,
        pub args: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CustomRunConfig {
        #[serde(flatten)]
        pub base: RunConfigBase,
        pub command: String,
    }
}

dto! {
    #[serde(tag = "type", rename_all = "camelCase")]
    pub enum RunConfig {
        Flutter(FlutterRunConfig),
        Android(AndroidRunConfig),
        Custom(CustomRunConfig),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunCommandPreview {
        pub argv: Vec<String>,
        pub command: String,
        pub errors: Vec<EnvIssue>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FlutterProject {
        pub dir: String,
        pub name: String,
        #[serde(rename = "type")]
        pub project_type: String,
        pub entrypoints: Vec<String>,
        pub platforms: Vec<String>,
        pub flavors: Vec<String>,
        pub needs_pub_get: bool,
        pub fvm: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub example: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AndroidModule {
        pub path: String,
        pub dir: String,
        #[serde(rename = "type")]
        pub module_type: String,
        pub manifest: Option<String>,
        pub launcher: bool,
        pub guessed: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AndroidProject {
        pub dir: String,
        pub name: String,
        pub framework: String,
        pub status: String,
        pub modules: Vec<AndroidModule>,
    }
}

dto! {
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum RunProject {
        Flutter(FlutterProject),
        Android(AndroidProject),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunDetectResult {
        pub root: String,
        pub projects: Vec<RunProject>,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FlutterEnv {
        pub sdk: Option<String>,
        pub source: Option<String>,
        pub version: Option<String>,
        pub dart: Option<String>,
        pub channel: Option<String>,
        pub fvm: bool,
        pub issues: Vec<EnvIssue>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AndroidEnv {
        pub sdk: Option<String>,
        pub adb: Option<String>,
        pub emulator: Option<String>,
        pub jdk: Option<String>,
        pub jdk_version: Option<u32>,
        pub gradlew: bool,
        pub issues: Vec<EnvIssue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub jdk_note: Option<String>,
    }
}

dto! {
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum RunEnv {
        Flutter(FlutterEnv),
        Android(AndroidEnv),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ToolchainMessage {
        pub status: String,
        pub text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub issue: Option<EnvIssue>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ToolchainCheck {
        pub name: String,
        pub status: String,
        pub summary: String,
        pub messages: Vec<ToolchainMessage>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ToolchainReport {
        pub kind: String,
        pub checks: Vec<ToolchainCheck>,
        pub error: Option<EnvIssue>,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunDevice {
        pub id: String,
        pub name: String,
        pub platform: String,
        pub emulator: bool,
        pub state: String,
        pub source: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunEmulator {
        pub id: String,
        pub name: String,
        pub source: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkMeta {
        pub path: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: f64,
        pub application_id: String,
        pub variant: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunSession {
        pub id: String,
        pub config_id: String,
        pub config_name: String,
        #[serde(rename = "type")]
        pub run_type: String,
        pub cwd: String,
        pub device_id: Option<String>,
        pub device_name: Option<String>,
        pub mode: Option<String>,
        pub state: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub started_at: f64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub ended_at: Option<f64>,
        pub app_id: Option<String>,
        pub vm_service_uri: Option<String>,
        pub devtools_uri: Option<String>,
        pub failure: Option<EnvIssue>,
        pub progress: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub apk: Option<ApkMeta>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunHistoryEntry {
        pub id: String,
        pub project: String,
        pub target: String,
        pub config: String,
        pub device: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub start: f64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub end: Option<f64>,
        pub exit_code: Option<i32>,
        #[cfg_attr(test, ts(type = "number"))]
        pub lines: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        pub pinned: bool,
        pub truncated: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub interrupted: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunLogLine {
        pub stream: String,
        pub text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub level: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub tag: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RunHistoryPage {
        pub id: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub offset: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub total: f64,
        pub lines: Vec<RunLogLine>,
    }
}
