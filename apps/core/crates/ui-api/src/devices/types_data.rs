use crate::git::fwd::dto;
use crate::wire::PreviewOutcome;
use serde_json::Value;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevFsEntry {
        pub name: String,
        pub kind: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub size: Option<f64>,
        pub modified: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub target: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevFsListOk {
        pub ok: bool,
        pub path: String,
        pub entries: Vec<DevFsEntry>,
        pub skipped: u32,
    }
}

pub type DevFsList = PreviewOutcome<DevFsListOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevFsOk {
        pub ok: bool,
    }
}

pub type DevFsResult = PreviewOutcome<DevFsOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevFsPulledOk {
        pub ok: bool,
        pub local: String,
        pub name: String,
        pub in_dir: String,
    }
}

pub type DevFsPulled = PreviewOutcome<DevFsPulledOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DevFsPushedOk {
        pub ok: bool,
        pub pushed: Vec<String>,
        pub skipped: Vec<String>,
    }
}

pub type DevFsPushed = PreviewOutcome<DevFsPushedOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfFrames {
        pub total: u32,
        pub janky: u32,
        pub janky_pct: f64,
        pub p50: Option<f64>,
        pub p90: Option<f64>,
        pub p95: Option<f64>,
        pub p99: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfMemory {
        pub total_pss: f64,
        pub java_heap: Option<f64>,
        pub native_heap: Option<f64>,
        pub graphics: Option<f64>,
        pub total_rss: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfColdStart {
        pub total_ms: Option<f64>,
        pub wait_ms: Option<f64>,
        pub launch_state: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfSample {
        pub id: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
        pub pkg: String,
        pub device: String,
        pub kind: String,
        pub frames: Option<PerfFrames>,
        pub memory: Option<PerfMemory>,
        pub cold_start: Option<PerfColdStart>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number", optional))]
        pub since_reset_ms: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfHistoryOk {
        pub ok: bool,
        pub pkg: String,
        pub samples: Vec<PerfSample>,
    }
}

pub type PerfHistory = PreviewOutcome<PerfHistoryOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfMeasureOk {
        pub ok: bool,
        pub sample: PerfSample,
        pub samples: Vec<PerfSample>,
    }
}

pub type PerfMeasure = PreviewOutcome<PerfMeasureOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PerfResetOk {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
    }
}

pub type PerfReset = PreviewOutcome<PerfResetOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDataFile {
        pub name: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub size: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub wal: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDataListOk {
        pub ok: bool,
        pub pkg: String,
        pub databases: Vec<AppDataFile>,
        pub prefs: Vec<AppDataFile>,
        pub skipped: u32,
    }
}

pub type AppDataList = PreviewOutcome<AppDataListOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDbTable {
        pub name: String,
        #[serde(rename = "type")]
        pub table_type: String,
        pub sql: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub rows: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDbOpenOk {
        pub ok: bool,
        pub handle: String,
        pub name: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: f64,
        pub tables: Vec<AppDbTable>,
        pub wal: String,
        pub wal_frames: u32,
    }
}

pub type AppDbOpen = PreviewOutcome<AppDbOpenOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDbRowsOk {
        pub ok: bool,
        pub columns: Vec<String>,
        #[cfg_attr(test, ts(type = "Array<Array<string | number | null | { blob: number }>>"))]
        pub rows: Vec<Vec<Value>>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub total: Option<f64>,
        pub truncated: bool,
    }
}

pub type AppDbRows = PreviewOutcome<AppDbRowsOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PrefEntry {
        pub key: String,
        #[serde(rename = "type")]
        pub pref_type: String,
        #[cfg_attr(test, ts(type = "string | Array<string>"))]
        pub value: Value,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppPrefsOk {
        pub ok: bool,
        pub name: String,
        pub entries: Vec<PrefEntry>,
        pub has_original: bool,
    }
}

pub type AppPrefs = PreviewOutcome<AppPrefsOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDataExportOk {
        pub ok: bool,
        pub local: String,
        pub name: String,
        pub in_dir: String,
        pub files: u32,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        pub skipped: u32,
    }
}

pub type AppDataExport = PreviewOutcome<AppDataExportOk>;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AppDataImportOk {
        pub ok: bool,
        pub pkg: String,
        pub files: u32,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
    }
}

pub type AppDataImport = PreviewOutcome<AppDataImportOk>;
