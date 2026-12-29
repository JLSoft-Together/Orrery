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
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub files: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cut: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub skipped: Option<Vec<String>>,
    }
}

dto! {
    pub struct ProjectRootFacts {
        pub root: String,
        pub repo: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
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
