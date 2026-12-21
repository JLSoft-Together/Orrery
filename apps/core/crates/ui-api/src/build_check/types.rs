use crate::git::fwd::dto;
use serde_json::{Map, Value};

dto! {
    pub struct BuildCheckRow {
        pub id: String,
        pub source: String,
        pub status: String,
        pub reason: String,
        #[cfg_attr(test, ts(type = "Record<string, string | number | Array<string>>"))]
        pub params: Map<String, Value>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildEntry {
        pub id: String,
        pub key: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
        pub machine: String,
        pub path: String,
        pub name: Option<String>,
        pub kind: Option<String>,
        pub application_id: Option<String>,
        pub version_name: Option<String>,
        pub version_code: Option<String>,
        pub min_sdk: Option<String>,
        pub target_sdk: Option<String>,
        pub debuggable: Option<bool>,
        pub permissions: Option<Vec<String>>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub file_size: Option<f64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub compressed: Option<f64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub size: Option<f64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub dex_methods: Option<f64>,
        pub test_ads: Option<Vec<String>>,
        pub cert_sha: Option<String>,
        pub cert_subject: Option<String>,
        pub cert_debug: bool,
        pub status: String,
        pub checks: Vec<BuildCheckRow>,
        pub files_truncated: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub skipped: Option<bool>,
    }
}

dto! {
    pub struct BuildChecked {
        pub ok: bool,
        pub entry: BuildEntry,
        pub skipped: bool,
        pub blocked: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cached: Option<bool>,
    }
}

dto! {
    pub struct BuildSkipped {
        pub ok: bool,
        pub skipped: bool,
        pub id: String,
    }
}

dto! {
    pub struct BuildHistory {
        pub ok: bool,
        pub machine: String,
        pub entries: Vec<BuildEntry>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum DeltaValue {
        Number(f64),
        Text(String),
    }
}

dto! {
    pub struct DeltaRow {
        pub id: String,
        pub unit: String,
        pub before: Option<DeltaValue>,
        pub after: Option<DeltaValue>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub delta: Option<f64>,
        pub trend: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DeltaManifest {
        pub version_name: Vec<Option<String>>,
        pub version_code: Vec<Option<String>>,
        pub application_id: Vec<Option<String>>,
        pub permissions_added: Vec<String>,
        pub permissions_removed: Vec<String>,
        pub test_ads_before: Vec<String>,
        pub test_ads_after: Vec<String>,
    }
}

dto! {
    pub struct DeltaFile {
        pub name: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub compressed: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildCompare {
        pub ok: bool,
        pub before: BuildEntry,
        pub after: BuildEntry,
        pub rows: Vec<DeltaRow>,
        pub manifest: DeltaManifest,
        pub added: Vec<DeltaFile>,
        pub removed: Vec<DeltaFile>,
        pub added_count: u32,
        pub removed_count: u32,
        pub files_partial: bool,
    }
}
