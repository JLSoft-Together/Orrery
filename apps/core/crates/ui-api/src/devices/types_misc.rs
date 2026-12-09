use crate::git::fwd::dto;
use crate::wire::PreviewOutcome;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkSizes {
        #[cfg_attr(test, ts(type = "number"))]
        pub compressed: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkGroup {
        #[serde(flatten)]
        pub sizes: ApkSizes,
        pub id: String,
        pub kind: String,
        pub sub: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub files: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkFile {
        #[serde(flatten)]
        pub sizes: ApkSizes,
        pub name: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkManifest {
        pub pkg: Option<String>,
        pub version_code: Option<String>,
        pub version_name: Option<String>,
        pub min_sdk: Option<String>,
        pub target_sdk: Option<String>,
        pub compile_sdk: Option<String>,
        pub debuggable: bool,
        pub permissions: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkReport {
        #[serde(flatten)]
        pub sizes: ApkSizes,
        pub path: String,
        pub name: String,
        pub kind: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub file_size: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub mtime: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub entries: f64,
        pub groups: Vec<ApkGroup>,
        pub top: Vec<ApkFile>,
        pub manifest: Option<ApkManifest>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub dex_methods: Option<f64>,
        #[cfg_attr(test, ts(type = "number"))]
        pub dex_files: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkSide {
        #[serde(flatten)]
        pub sizes: ApkSizes,
        pub name: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub file_size: f64,
        pub version_name: Option<String>,
        pub version_code: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub analyzed_at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkGroupDelta {
        pub id: String,
        pub kind: String,
        pub sub: Option<String>,
        pub before: Option<ApkSizes>,
        pub after: Option<ApkSizes>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkFileDelta {
        pub name: String,
        pub before: Option<ApkSizes>,
        pub after: Option<ApkSizes>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkDiff {
        pub before: ApkSide,
        pub after: ApkSide,
        pub groups: Vec<ApkGroupDelta>,
        pub added: Vec<ApkFileDelta>,
        pub removed: Vec<ApkFileDelta>,
        pub changed: Vec<ApkFileDelta>,
        #[cfg_attr(test, ts(type = "number"))]
        pub added_count: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub removed_count: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub changed_count: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkAnalyzeOk {
        pub ok: bool,
        pub report: ApkReport,
        pub previous: Option<ApkSide>,
        pub diff: Option<ApkDiff>,
    }
}

pub type ApkResult = PreviewOutcome<ApkAnalyzeOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ApkCompareOk {
        pub ok: bool,
        pub other: ApkReport,
        pub diff: ApkDiff,
    }
}

pub type ApkCompareResult = PreviewOutcome<ApkCompareOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CaptureConfig {
        pub dir: Option<String>,
        pub as_file: bool,
        pub keep_days: u32,
        pub max_gb: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CaptureStatus {
        pub config: CaptureConfig,
        pub active: Option<String>,
        pub problem: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CaptureShotOk {
        pub ok: bool,
        pub path: String,
    }
}

pub type CaptureShot = PreviewOutcome<CaptureShotOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PhoneState {
        pub enabled: bool,
        pub channel: String,
        pub idle_minutes: u32,
        pub configured: bool,
        pub host: Option<String>,
        pub keychain: bool,
        pub last_error: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PhoneSetOk {
        pub ok: bool,
        pub state: PhoneState,
    }
}

pub type PhoneSetResult = PreviewOutcome<PhoneSetOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PhoneTestOk {
        pub ok: bool,
    }
}

pub type PhoneTestResult = PreviewOutcome<PhoneTestOk>;
