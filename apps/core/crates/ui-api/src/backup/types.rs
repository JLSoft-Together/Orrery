use crate::git::fwd::dto;
use std::collections::BTreeMap;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BackupSection {
        pub id: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub count: f64,
        pub missing_paths: Vec<String>,
    }
}

dto! {
    pub struct BackupFailure {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum BackupOutcome<T> {
        Failed(BackupFailure),
        Done(T),
    }
}

dto! {
    pub struct BackupExported {
        pub ok: bool,
        pub file: String,
        pub sections: Vec<BackupSection>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BackupPreview {
        pub ok: bool,
        pub token: String,
        pub file: String,
        pub app: String,
        pub platform: String,
        pub created_at: String,
        pub sections: Vec<BackupSection>,
        pub github: Vec<String>,
    }
}

dto! {
    pub struct BackupApplied {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "Record<string, string>"))]
        pub local: BTreeMap<String, String>,
        pub github: Vec<String>,
    }
}
