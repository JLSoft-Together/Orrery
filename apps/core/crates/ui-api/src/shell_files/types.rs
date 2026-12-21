use crate::git::fwd::dto;

dto! {
    pub struct PreviewTarget {
        pub url: String,
        pub root: String,
        pub token: String,
        pub origin: String,
    }
}

dto! {
    pub struct LogsOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub path: Option<String>,
    }
}

dto! {
    pub struct BugReportItem {
        pub name: String,
        pub bytes: f64,
        pub kind: String,
    }
}

dto! {
    pub struct BugReportPreview {
        pub ok: bool,
        pub items: Vec<BugReportItem>,
        pub limit: f64,
    }
}

dto! {
    pub struct BugReportSaved {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub files: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cut: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub skipped: Option<Vec<String>>,
    }
}

dto! {
    pub struct ProjectRootFacts {
        pub root: String,
        pub repo: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub common: Option<String>,
    }
}

dto! {
    pub struct PreviewFileList {
        pub root: String,
        pub files: Vec<String>,
        pub truncated: bool,
        pub source: String,
    }
}
