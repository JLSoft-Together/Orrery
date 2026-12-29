use crate::git::fwd::dto;

dto! {
    pub struct AgentDataMove {
        pub agent: String,
        pub source: String,
        pub target: String,
        pub backup: String,
        pub at: f64,
        pub phase: String,
        #[serde(rename = "originalDeleted")]
        pub original_deleted: bool,
    }
}

dto! {
    pub struct AgentDataPlace {
        pub agent: String,
        pub root: String,
        pub exists: bool,
        #[serde(rename = "linkTarget")]
        pub link_target: Option<String>,
        #[serde(rename = "move")]
        pub moved: Option<AgentDataMove>,
    }
}

dto! {
    pub struct AgentDataState {
        pub places: Vec<AgentDataPlace>,
        #[serde(rename = "claudeApp")]
        pub claude_app: Option<String>,
        pub busy: Option<String>,
        pub recovered: Vec<String>,
    }
}

dto! {
    pub struct AgentDataEntry {
        pub name: String,
        pub dir: bool,
        pub link: Option<String>,
        pub files: f64,
        pub bytes: f64,
        #[serde(rename = "newestMs")]
        pub newest_ms: Option<f64>,
    }
}

dto! {
    pub struct AgentDataGroup {
        pub id: String,
        pub kind: String,
        pub cleanable: bool,
        #[serde(rename = "idleOnly")]
        pub idle_only: bool,
        pub files: f64,
        pub bytes: f64,
        pub entries: Vec<AgentDataEntry>,
    }
}

dto! {
    pub struct AgentDataRoot {
        pub agent: String,
        pub root: String,
        pub exists: bool,
        pub files: f64,
        pub bytes: f64,
        pub groups: Vec<AgentDataGroup>,
    }
}

dto! {
    pub struct AgentDataProc {
        pub pid: f64,
        pub name: String,
    }
}

dto! {
    pub struct AgentDataOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub procs: Option<Vec<AgentDataProc>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub files: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub skipped: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
    }
}

dto! {
    pub struct AgentDataProgress {
        pub op: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agent: Option<String>,
        pub files: f64,
        pub bytes: f64,
        #[serde(default, rename = "totalBytes", skip_serializing_if = "Option::is_none")]
        pub total_bytes: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub phase: Option<String>,
    }
}

dto! {
    pub struct ResKillResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub killed: Option<f64>,
    }
}
