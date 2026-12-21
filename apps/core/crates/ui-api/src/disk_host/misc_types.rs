use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskApp {
        pub id: String,
        pub name: String,
        pub publisher: Option<String>,
        pub version: Option<String>,
        pub installed_at: Option<f64>,
        pub size: Option<f64>,
        pub size_from: Option<String>,
        pub location: Option<String>,
        pub source: String,
        pub scope: String,
        pub arch: Option<String>,
        pub bundle_id: Option<String>,
        pub last_used: Option<f64>,
        pub uninstall: Option<String>,
        pub blocked: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskAppsList {
        pub apps: Vec<DiskApp>,
        pub ms: f64,
        pub ok: bool,
        pub store_apps: String,
        pub removed: Vec<DiskApp>,
    }
}

dto! {
    pub struct DiskAppsOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub mode: Option<String>,
    }
}

dto! {
    pub struct DiskAppLeftover {
        pub path: String,
        pub base: String,
        #[serde(rename = "match")]
        pub matched: String,
        pub size: Option<f64>,
        pub file: bool,
    }
}

dto! {
    pub struct DiskAppLeftovers {
        pub id: String,
        pub installed: bool,
        pub items: Vec<DiskAppLeftover>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskRamProc {
        pub pid: f64,
        pub ppid: Option<f64>,
        pub start: String,
        pub name: String,
        pub ram_bytes: Option<f64>,
        pub cpu: Option<f64>,
        pub tag: Option<String>,
        pub lock: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskRamSnapshot {
        pub at: f64,
        pub ok: bool,
        pub total_mem: f64,
        pub free_mem: f64,
        pub cpus: f64,
        pub procs: Vec<DiskRamProc>,
    }
}

dto! {
    pub struct DiskRamKill {
        pub ok: bool,
        pub killed: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub lock: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct SysSample {
        pub cpu: Option<f64>,
        pub ram: Option<f64>,
        pub total_bytes: f64,
        pub used_bytes: f64,
        pub threads: f64,
    }
}
