use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildDir {
        pub rel: String,
        pub name: String,
        pub kind: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub files: f64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub newest_ms: Option<f64>,
        pub reinstall: bool,
    }
}

dto! {
    pub struct BuildProject {
        pub root: String,
        pub git: bool,
        pub dirs: Vec<BuildDir>,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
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
        #[cfg_attr(test, ts(optional))]
        pub trash: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub busy: Option<Vec<BuildBusy>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub ignore_daemons: Option<bool>,
    }
}

dto! {
    pub struct BuildDaemon {
        #[cfg_attr(test, ts(type = "number"))]
        pub pid: f64,
        pub start: String,
        pub name: String,
    }
}

dto! {
    pub struct BuildCleanResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub dirs: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub failed: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub removed: Option<Vec<BuildCleanItem>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub holders: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub daemons: Option<Vec<BuildDaemon>>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BuildProgress {
        pub op: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub root: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub dirs: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub total_bytes: Option<f64>,
    }
}
