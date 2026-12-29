use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildDir {
        pub rel: String,
        pub name: String,
        pub kind: String,
        pub bytes: f64,
        pub files: f64,
        pub newest_ms: Option<f64>,
        pub reinstall: bool,
    }
}

dto! {
    pub struct BuildProject {
        pub root: String,
        pub git: bool,
        pub dirs: Vec<BuildDir>,
        pub bytes: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
    }
}

dto! {
    pub struct BuildCleanItem {
        pub root: String,
        pub rel: String,
    }
}

dto! {
    pub struct BuildBusy {
        pub name: String,
        pub cwd: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildCleanRequest {
        pub items: Vec<BuildCleanItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub trash: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub busy: Option<Vec<BuildBusy>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ignore_daemons: Option<bool>,
    }
}

dto! {
    pub struct BuildDaemon {
        pub pid: f64,
        pub start: String,
        pub name: String,
    }
}

dto! {
    pub struct BuildCleanResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dirs: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub failed: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub removed: Option<Vec<BuildCleanItem>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub holders: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub daemons: Option<Vec<BuildDaemon>>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildProgress {
        pub op: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub root: Option<String>,
        pub dirs: f64,
        pub bytes: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub total_bytes: Option<f64>,
    }
}
