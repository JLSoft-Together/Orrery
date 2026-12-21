use crate::git::fwd::dto;
use serde_json::Value;

dto! {
    pub struct OpFailure {
        pub ok: bool,
        pub error: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub file: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum OpOutcome<T> {
        Failed(OpFailure),
        Done(T),
    }
}

dto! {
    pub struct QaOk {
        pub ok: bool,
    }
}

dto! {
    pub struct QaFile {
        pub ok: bool,
        pub file: String,
    }
}

dto! {
    pub struct QaStamp {
        pub ok: bool,
        pub stamp: String,
    }
}

dto! {
    pub struct QaImage {
        pub ok: bool,
        pub png: String,
    }
}

dto! {
    pub struct QaScenario {
        pub flow: String,
        pub file: String,
        pub name: Option<String>,
        pub package: Option<String>,
        pub ops: Vec<String>,
        pub error: Option<String>,
    }
}

dto! {
    pub struct QaScnSummary {
        pub stamp: String,
        pub device: String,
        pub flows: Vec<Value>,
        pub stopped: bool,
    }
}

dto! {
    pub struct QaScnList {
        pub ok: bool,
        pub dir: String,
        pub scenarios: Vec<QaScenario>,
        pub runner: bool,
        pub node: bool,
        pub running: bool,
        pub last: Option<QaScnSummary>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCaseStarted {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub started_at: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub seg_ms: f64,
        pub segs_max: u32,
    }
}

dto! {
    pub struct QaMark {
        #[cfg_attr(test, ts(type = "number"))]
        pub ms: f64,
        pub note: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaLiveCase {
        pub device: String,
        pub root: String,
        pub package: String,
        pub stamp: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub started_at: f64,
        pub marks: Vec<QaMark>,
        pub segments: u32,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCaseState {
        pub ok: bool,
        pub live: Vec<QaLiveCase>,
        #[cfg_attr(test, ts(type = "number"))]
        pub seg_ms: f64,
        pub segs_max: u32,
    }
}

dto! {
    pub struct QaMarked {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub ms: f64,
        pub count: u32,
    }
}

dto! {
    pub struct QaCaseDevice {
        pub label: String,
        pub model: Option<String>,
        pub android: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCaseBuild {
        pub version_name: Option<String>,
        pub version_code: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCrash {
        pub key: String,
        pub kind: String,
        pub exception: String,
        pub head: String,
        pub top: Vec<String>,
        pub count: u32,
        #[cfg_attr(test, ts(type = "number"))]
        pub first_ms: f64,
        pub times: Vec<f64>,
        pub own: Option<bool>,
        pub lines: Vec<String>,
    }
}

dto! {
    pub struct QaTimelineEntry {
        #[serde(rename = "type")]
        pub kind: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub ms: f64,
        pub label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub key: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCase {
        #[cfg_attr(test, ts(type = "number"))]
        pub v: f64,
        pub stamp: String,
        pub package: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub started_at: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub ended_at: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub duration_ms: f64,
        pub device: QaCaseDevice,
        pub build: QaCaseBuild,
        pub videos: Vec<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub seg_ms: f64,
        pub marks: Vec<QaMark>,
        pub crashes: Vec<QaCrash>,
        pub timeline: Vec<QaTimelineEntry>,
        pub jank: Value,
        pub note: String,
        pub log_file: String,
        pub log_lines: u32,
        pub log_truncated: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub dir: Option<String>,
    }
}

dto! {
    pub struct QaCaseDone {
        pub ok: bool,
        pub case: QaCase,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaCaseRow {
        pub stamp: String,
        pub package: Option<String>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub started_at: Option<f64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub duration_ms: Option<f64>,
        pub crashes: u32,
        pub marks: u32,
        pub device: Option<String>,
    }
}

dto! {
    pub struct QaCaseList {
        pub ok: bool,
        pub dir: String,
        pub cases: Vec<QaCaseRow>,
    }
}

dto! {
    pub struct QaWatchLive {
        pub device: String,
        pub label: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub since: f64,
    }
}

dto! {
    pub struct QaWatchSig {
        pub key: String,
        pub kind: String,
        pub exception: String,
        pub package: Option<String>,
        pub top: Vec<String>,
        pub lines: Vec<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub count: f64,
        pub devices: Vec<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub first: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub last: f64,
    }
}

dto! {
    pub struct QaWatchState {
        pub ok: bool,
        pub live: Vec<QaWatchLive>,
        pub sigs: Vec<QaWatchSig>,
        pub max: u32,
    }
}

dto! {
    pub struct QaItem {
        pub id: String,
        pub screen: String,
        pub step: String,
        pub expect: String,
        pub tag: Option<String>,
    }
}

dto! {
    pub struct QaChecklist {
        pub ok: bool,
        pub exists: bool,
        pub source: String,
        pub file: String,
        pub items: Vec<QaItem>,
    }
}

dto! {
    pub struct QaChecklistExport {
        pub ok: bool,
        pub file: String,
        pub fails: u32,
        pub checked: u32,
        pub total: u32,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct QaFailed {
        pub ok: bool,
        pub line: String,
        pub shot: Option<String>,
        pub todo: Option<String>,
        pub shot_tried: bool,
    }
}
