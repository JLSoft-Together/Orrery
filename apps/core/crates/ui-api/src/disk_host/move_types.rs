use crate::git::fwd::dto;

dto! {
    pub struct DiskMoveCandidate {
        pub id: String,
        pub path: String,
        pub kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub guide: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub block: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub size: Option<f64>,
    }
}

dto! {
    pub struct DiskMoveVolume {
        pub mount: String,
        pub label: String,
        pub free: f64,
        pub total: f64,
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub reason: Option<String>,
    }
}

dto! {
    pub struct DiskMovePlan {
        pub id: String,
        pub candidate: String,
        pub source: String,
        pub target: String,
        pub bytes: f64,
        pub files: f64,
        pub volume: String,
        pub need: f64,
        pub free: f64,
    }
}

dto! {
    pub struct DiskMovePlanOutcome {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub plan: Option<DiskMovePlan>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub holder: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskMoveOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cancelled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub rolled_back: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub leftover: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub holder: Option<String>,
    }
}

dto! {
    pub struct DiskMoveRecord {
        pub id: String,
        pub source: String,
        pub target: String,
        pub at: f64,
        pub bytes: f64,
        pub files: f64,
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub leftover: Option<String>,
    }
}

dto! {
    pub struct DiskMovePending {
        pub id: String,
        pub kind: String,
        pub source: String,
        pub target: String,
        pub stage: String,
    }
}

dto! {
    pub struct DiskMoveState {
        pub moves: Vec<DiskMoveRecord>,
        pub pending: Vec<DiskMovePending>,
        pub running: Option<String>,
    }
}
