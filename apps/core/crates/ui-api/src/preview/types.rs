use crate::git::fwd::dto;
use serde_json::Value;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutFailure {
        pub ok: bool,
        pub code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum LayoutOutcome<T> {
        Failed(LayoutFailure),
        Done(T),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutBundleStatus {
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pct: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dir: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutJdk {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub home: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub version: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutStatus {
        pub bundle: LayoutBundleStatus,
        pub jdk: LayoutJdk,
        pub daemon: String,
        pub jar: bool,
        pub api_level: u32,
        pub stage: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutInstallStatus {
        pub available: bool,
        pub installed: bool,
        pub version: Option<String>,
        pub pinned_version: Option<String>,
        pub size_bytes: f64,
        pub download_bytes: f64,
        pub bundle: LayoutBundleStatus,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutUninstall {
        pub ok: bool,
        pub status: LayoutInstallStatus,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutOk {
        pub ok: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutRenderOk {
        pub ok: bool,
        pub width: f64,
        pub height: f64,
        pub view_tree: Value,
        pub diagnostics: Vec<Value>,
        pub render_ms: f64,
        pub framework_only: bool,
        pub builtin_libs: bool,
        pub source_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub prebuilt_at: Option<f64>,
        pub png_url: Option<String>,
        pub cached: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DrawableSwatch {
        pub state: String,
        pub color: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DrawableRenderOk {
        pub ok: bool,
        pub kind: String,
        pub png_url: Option<String>,
        pub width: f64,
        pub height: f64,
        pub swatches: Option<Vec<DrawableSwatch>>,
        pub diagnostics: Vec<Value>,
        pub render_ms: f64,
        pub framework_only: bool,
        pub builtin_libs: bool,
        pub source_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub prebuilt_at: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutTarget {
        pub root: String,
        pub module: String,
        pub name: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutLibrary {
        pub module: String,
        pub candidates: Vec<String>,
        pub linked: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutModelState {
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub at: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub res_count: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub classpath_count: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub warnings: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub since: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutModelInfo {
        pub target: Option<LayoutTarget>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub library: Option<LayoutLibrary>,
        pub state: LayoutModelState,
        pub has_model: bool,
        pub themes: Vec<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code_changed: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutsSaveOk {
        pub ok: bool,
        pub layout: Value,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LayoutsFailure {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum LayoutsSaveResult {
        Failed(LayoutsFailure),
        Done(LayoutsSaveOk),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpEntry {
        pub id: String,
        pub file: String,
        pub line: u32,
        pub symbol: String,
        pub label: String,
        pub call: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub kind: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub skipped: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpScanResult {
        pub flutter: bool,
        pub root: Option<String>,
        pub entries: Vec<FwpEntry>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpBuildError {
        pub file: String,
        pub line: u32,
        pub col: u32,
        pub message: String,
        pub severity: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpError {
        pub code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub build: Option<FwpBuildError>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entry: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpSnapshot {
        pub state: String,
        pub root: Option<String>,
        pub device_id: Option<String>,
        pub app_id: Option<String>,
        pub current: Option<String>,
        pub progress: Option<String>,
        pub error: Option<FwpError>,
        pub entries: Vec<FwpEntry>,
        pub log: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct FwpFailure {
        pub ok: bool,
        pub error: FwpError,
    }
}

dto! {
    #[serde(untagged)]
    pub enum FwpResult {
        Failed(FwpFailure),
        Done(LayoutOk),
    }
}
