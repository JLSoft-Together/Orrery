use crate::git::fwd::dto;
use std::collections::BTreeMap;

dto! {
    pub struct DiskVolume {
        pub mount: String,
        pub label: String,
        pub fs: String,
        pub kind: String,
        pub network: bool,
        pub total: f64,
        pub free: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskMapStatus {
        pub scanning: bool,
        pub paused: bool,
        pub indexed: bool,
        pub roots: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub scanned_at: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub entries: Option<f64>,
    }
}

dto! {
    pub struct DiskStarted {
        pub started: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    pub struct DiskEntry {
        pub path: String,
        pub name: String,
        pub size: f64,
        pub dir: bool,
        pub mtime: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cloud: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub kind: Option<String>,
    }
}

dto! {
    pub struct DiskChildren {
        pub path: String,
        pub size: f64,
        pub total: f64,
        pub items: Vec<DiskEntry>,
    }
}

dto! {
    pub struct DiskSearch {
        pub total: f64,
        pub ms: f64,
        pub items: Vec<DiskEntry>,
    }
}

dto! {
    pub struct DiskDeleted {
        pub path: String,
        pub size: f64,
    }
}

dto! {
    pub struct DiskDeleteFailed {
        pub path: String,
        pub reason: String,
    }
}

dto! {
    pub struct DiskDeleteOutcome {
        pub done: Vec<DiskDeleted>,
        pub failed: Vec<DiskDeleteFailed>,
        pub freed: f64,
        pub permanent: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cancelled: Option<bool>,
    }
}

dto! {
    pub struct DiskHistoryEntry {
        pub at: f64,
        pub action: String,
        pub count: f64,
        pub freed: f64,
        pub paths: Vec<String>,
        pub failed: f64,
    }
}

dto! {
    pub struct DiskSizes {
        pub version: String,
        pub sizes: BTreeMap<String, Option<f64>>,
    }
}

dto! {
    pub struct DiskSnapMeta {
        pub id: String,
        pub at: f64,
        pub bytes: f64,
        pub roots: Vec<String>,
    }
}

dto! {
    pub struct DiskSnapRow {
        pub path: String,
        pub name: String,
        pub before: f64,
        pub after: f64,
        pub delta: f64,
        pub state: String,
    }
}

dto! {
    pub struct DiskSnapCompare {
        pub base: DiskSnapMeta,
        pub path: String,
        pub covered: bool,
        pub rows: Vec<DiskSnapRow>,
        pub top: Vec<DiskSnapRow>,
    }
}

dto! {
    pub struct DiskScheduleLast {
        pub at: f64,
        pub ok: bool,
    }
}

dto! {
    pub struct DiskSchedule {
        pub freq: String,
        pub telegram: bool,
        pub last: Option<DiskScheduleLast>,
        pub running: bool,
        pub paused: bool,
    }
}
