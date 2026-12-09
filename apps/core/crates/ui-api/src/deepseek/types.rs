use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DeepSeekStatus {
        pub installed: bool,
        pub needs_download: bool,
        pub version: Option<String>,
        pub logged_in: Option<bool>,
        pub telemetry: Option<bool>,
        pub install_route: Option<String>,
        pub origin: Option<String>,
        pub sync: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub synced_at: Option<f64>,
        pub busy: Option<String>,
    }
}

dto! {
    pub struct DeepSeekResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
    }
}

dto! {
    pub struct DeepSeekUpdateCheck {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub current: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub latest: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub newer: Option<bool>,
    }
}

dto! {
    pub struct DeepSeekSyncFile {
        pub id: String,
        pub file: String,
        pub action: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub reason: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DeepSeekSyncResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub files: Option<Vec<DeepSeekSyncFile>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub mcp_added: Option<Vec<String>>,
    }
}

dto! {
    #[serde(tag = "phase", rename_all = "lowercase")]
    pub enum DeepSeekEvent {
        Install {
            line: String,
        },
        Download {
            #[cfg_attr(test, ts(type = "number"))]
            mb: f64,
            #[serde(rename = "totalMb")]
            #[cfg_attr(test, ts(type = "number | null"))]
            total_mb: Option<f64>,
            #[cfg_attr(test, ts(type = "number | null"))]
            pct: Option<f64>,
        },
    }
}
