use crate::git::fwd::dto;
use serde_json::{Map, Value};

dto! {
    pub struct ReleaseFailure {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ReleaseOutcome<T> {
        Failed(ReleaseFailure),
        Done(T),
    }
}

dto! {
    pub struct ReleaseFinding {
        pub rule: String,
        pub section: String,
        pub status: String,
        pub detail: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub params: Option<Map<String, Value>>,
        pub file: Option<String>,
        pub line: Option<f64>,
    }
}

dto! {
    pub struct ReleaseVersion {
        pub code: Option<f64>,
        pub name: Option<String>,
    }
}

dto! {
    pub struct ReleaseMark {
        pub code: Option<f64>,
        pub name: Option<String>,
        pub at: f64,
    }
}

dto! {
    pub struct ReleaseCert {
        pub sha256: String,
        pub at: f64,
    }
}

dto! {
    pub struct ReleaseApp {
        pub kind: String,
        pub dir: String,
        pub name: String,
        pub version: ReleaseVersion,
        pub released: Option<ReleaseMark>,
        pub cert: Option<ReleaseCert>,
        pub findings: Vec<ReleaseFinding>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ReleaseChecked {
        pub ok: bool,
        pub root: String,
        pub apps: Vec<ReleaseApp>,
        pub checked_at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ReleaseVerified {
        pub ok: bool,
        pub file: String,
        pub artifact: String,
        pub sha256: String,
        pub subject: Option<String>,
        pub debug_key: bool,
        pub finding: ReleaseFinding,
    }
}
