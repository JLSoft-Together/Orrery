use crate::git::fwd::dto;
use serde_json::Value;
use std::collections::BTreeMap;

fn is_false(b: &bool) -> bool {
    !*b
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskCleanCategory {
        pub id: String,
        pub group: String,
        pub preselect: bool,
        pub title_key: String,
        pub hint_key: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskCleanItem {
        pub path: String,
        pub size: f64,
        pub group: String,
        pub category: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub kind: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub project: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_touched: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub restore: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locked: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub action: Option<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        pub file: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub files: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        pub unknown: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        pub hold: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        pub warn: bool,
    }
}

dto! {
    pub struct DiskCleanScan {
        pub items: Vec<DiskCleanItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub busy: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cancelled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub notes: Option<BTreeMap<String, Value>>,
    }
}

dto! {
    pub struct DiskCleanCommandOutcome {
        pub done: bool,
        pub freed: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cancelled: Option<bool>,
    }
}
