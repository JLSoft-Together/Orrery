use crate::git::fwd::dto;
use crate::wire::PreviewOutcome;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevOk {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub skipped: Option<Vec<String>>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BundleInfoOk {
        pub ok: bool,
        pub pkg: String,
        pub version_name: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub file_size: f64,
        pub obb: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub skipped: Option<Vec<String>>,
    }
}

pub type BundleInfo = PreviewOutcome<BundleInfoOk>;

pub type DevResult = PreviewOutcome<DevOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevBatch {
        pub id: String,
        pub result: DevResult,
    }
}

pub type DevBatchResult = PreviewOutcome<Vec<DevBatch>>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AdbDevice {
        pub id: String,
        pub state: String,
        pub transport: String,
        pub model: Option<String>,
        pub product: Option<String>,
        pub device: Option<String>,
        pub transport_id: Option<String>,
        pub alias: Option<String>,
        pub name: String,
        pub online: bool,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub last_seen: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub screen_off: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevSnapshot {
        pub adb: Option<String>,
        pub devices: Vec<AdbDevice>,
        pub auto_connect: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub agent_input: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevInputOk {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub via: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub x: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub y: Option<i32>,
    }
}

pub type DevInputResult = PreviewOutcome<DevInputOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevClip {
        pub ok: bool,
        pub text: Option<String>,
        pub truncated: bool,
    }
}

pub type DevClipResult = PreviewOutcome<DevClip>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QrStart {
        pub id: String,
        pub payload: String,
    }
}

pub type QrStartResult = PreviewOutcome<QrStart>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevCaptureOk {
        pub ok: bool,
        pub png: String,
        pub width: u32,
        pub height: u32,
    }
}

pub type DevCapture = PreviewOutcome<DevCaptureOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiNode {
        pub parent: i32,
        pub depth: u32,
        pub cls: String,
        pub res_id: String,
        pub text: String,
        pub desc: String,
        pub pkg: String,
        pub bounds: Vec<i32>,
        pub clickable: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub focusable: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiDumpOk {
        pub ok: bool,
        pub nodes: Vec<DevUiNode>,
        pub rotation: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub density: Option<f64>,
    }
}

pub type DevUiDump = PreviewOutcome<DevUiDumpOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiDensity {
        pub physical: Option<f64>,
        #[serde(rename = "override")]
        pub density_override: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiLocale {
        pub supported: bool,
        pub pkg: Option<String>,
        pub current: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiState {
        pub sdk: Option<i32>,
        pub night: Option<String>,
        pub font_scale: f64,
        pub density: DevUiDensity,
        pub animations_off: bool,
        pub locale: DevUiLocale,
        pub changed: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevUiOk {
        pub ok: bool,
        pub state: DevUiState,
    }
}

pub type DevUiResult = PreviewOutcome<DevUiOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevDeepLink {
        pub activity: String,
        pub exported: bool,
        pub launcher: bool,
        pub links: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevManifestOk {
        pub ok: bool,
        pub manifest: String,
        pub pkg: Option<String>,
        pub activities: Vec<DevDeepLink>,
        pub locales: Vec<String>,
    }
}

pub type DevManifest = PreviewOutcome<DevManifestOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AvdInfo {
        pub name: String,
        pub display_name: String,
        pub api: Option<i32>,
        pub abi: Option<String>,
        pub device: Option<String>,
        pub tag: Option<String>,
        pub serial: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AvdListOk {
        pub ok: bool,
        pub avds: Vec<AvdInfo>,
    }
}

pub type AvdList = PreviewOutcome<AvdListOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PkgVersionOk {
        pub ok: bool,
        pub installed: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub version_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number | null", optional))]
        pub version_code: Option<f64>,
    }
}

pub type PkgVersion = PreviewOutcome<PkgVersionOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct VariantOk {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub restored: Option<bool>,
    }
}

pub type VariantResult = PreviewOutcome<VariantOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuiltApkOk {
        pub ok: bool,
        pub apk: String,
        pub app_id: Option<String>,
    }
}

pub type BuiltApk = PreviewOutcome<BuiltApkOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RecStartOk {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub started_at: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub limit_ms: f64,
    }
}

pub type RecStart = PreviewOutcome<RecStartOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RecStopOk {
        pub ok: bool,
        pub token: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub duration_ms: f64,
        pub frames: Vec<String>,
        pub frames_failed: u32,
    }
}

pub type RecStop = PreviewOutcome<RecStopOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RecSaveOk {
        pub ok: bool,
        pub name: String,
    }
}

pub type RecSave = PreviewOutcome<RecSaveOk>;
