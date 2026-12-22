use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DevErrorCode {
    Denied,
    Invalid,
    AdbMissing,
    ConnectFailed,
    PairFailed,
    NotConnected,
    NoIp,
    TcpipFailed,
    Timeout,
    MdnsUnavailable,
    NoDevices,
    Cancelled,
    CaptureFailed,
    Secure,
    DumpFailed,
    LaunchFailed,
    NoManifest,
    Unsupported,
    Busy,
    RecordFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DevInstallError {
    Restricted,
    Storage,
    Signature,
    Downgrade,
    Abi,
    Offline,
    Unauthorized,
    Timeout,
    #[serde(rename = "bad-bundle")]
    BadBundle,
    #[serde(rename = "unsafe-bundle")]
    UnsafeBundle,
    Encrypted,
    #[serde(rename = "too-large")]
    TooLarge,
    #[serde(rename = "no-split")]
    NoSplit,
    #[serde(rename = "obb-failed")]
    ObbFailed,
    #[serde(rename = "asset-pack")]
    AssetPack,
    #[serde(rename = "disk-full")]
    DiskFull,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DevInstallFailCode {
    Install(DevInstallError),
    Dev(DevErrorCode),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevFailure {
    pub ok: bool,
    pub error: DevErrorCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "InstallWire", into = "InstallWire")]
pub enum DevInstallResult {
    Ok,
    Failed { error: DevInstallFailCode, detail: Option<String> },
}

#[derive(Serialize, Deserialize)]
struct InstallWire {
    ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error: Option<DevInstallFailCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

impl From<InstallWire> for DevInstallResult {
    fn from(w: InstallWire) -> Self {
        match (w.ok, w.error) {
            (false, Some(error)) => DevInstallResult::Failed { error, detail: w.detail },
            _ => DevInstallResult::Ok,
        }
    }
}

impl From<DevInstallResult> for InstallWire {
    fn from(r: DevInstallResult) -> Self {
        match r {
            DevInstallResult::Ok => InstallWire { ok: true, error: None, detail: None },
            DevInstallResult::Failed { error, detail } => InstallWire { ok: false, error: Some(error), detail },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "PkgWire", into = "PkgWire")]
pub enum DevPkgVersion {
    NotInstalled,
    Installed { version_name: String, version_code: Option<f64> },
    Failed(DevFailure),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PkgWire {
    ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    installed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version_code: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error: Option<DevErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

impl From<PkgWire> for DevPkgVersion {
    fn from(w: PkgWire) -> Self {
        if !w.ok {
            return DevPkgVersion::Failed(DevFailure { ok: false, error: w.error.unwrap_or(DevErrorCode::Denied), detail: w.detail });
        }
        if w.installed == Some(true) {
            DevPkgVersion::Installed { version_name: w.version_name.unwrap_or_default(), version_code: w.version_code }
        } else {
            DevPkgVersion::NotInstalled
        }
    }
}

impl From<DevPkgVersion> for PkgWire {
    fn from(p: DevPkgVersion) -> Self {
        let blank = PkgWire { ok: true, installed: None, version_name: None, version_code: None, error: None, detail: None };
        match p {
            DevPkgVersion::NotInstalled => PkgWire { installed: Some(false), ..blank },
            DevPkgVersion::Installed { version_name, version_code } => PkgWire { installed: Some(true), version_name: Some(version_name), version_code, ..blank },
            DevPkgVersion::Failed(f) => PkgWire { ok: false, error: Some(f.error), detail: f.detail, ..blank },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum DevVariantRequest {
    Apply {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        night: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "fontScale")]
        font_scale: Option<f64>,
    },
    Restore {
        id: String,
    },
    Sweep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevVariantResult {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevBuiltApk {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apk: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub const UNAVAILABLE: DevFailure = DevFailure { ok: false, error: DevErrorCode::Denied, detail: None };

impl DevPkgVersion {
    pub fn is_ok(&self) -> bool {
        !matches!(self, DevPkgVersion::Failed(_))
    }
}
