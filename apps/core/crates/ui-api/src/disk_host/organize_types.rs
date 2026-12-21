use crate::git::fwd::dto;

dto! {
    pub struct OrganizeRule {
        pub kind: String,
        pub value: String,
        pub folder: String,
    }
}

dto! {
    pub struct OrganizeSettings {
        pub sources: Vec<String>,
        pub source: String,
        pub mode: String,
        pub kinds: Vec<String>,
        pub rules: Vec<OrganizeRule>,
        pub auto: bool,
    }
}

dto! {
    pub struct OrganizeSource {
        pub path: String,
        pub label: String,
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub reason: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct OrganizeRunSummary {
        pub id: String,
        pub at: f64,
        pub source: String,
        pub mode: String,
        pub auto: bool,
        pub moved: f64,
        pub bytes: f64,
        pub undone: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub undone_at: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub restored: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub conflicts: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct OrganizeState {
        pub settings: OrganizeSettings,
        pub sources: Vec<OrganizeSource>,
        pub runs: Vec<OrganizeRunSummary>,
        pub watching: Vec<String>,
        pub stable_ms: f64,
    }
}

dto! {
    pub struct OrganizeAddSource {
        pub state: OrganizeState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub reason: Option<String>,
    }
}

dto! {
    pub struct OrganizeSkip {
        pub name: String,
        pub reason: String,
    }
}

dto! {
    pub struct OrganizePlanItem {
        pub id: String,
        pub name: String,
        pub folder: String,
        pub target: String,
        pub size: f64,
        pub mtime: f64,
        pub kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub rule: Option<f64>,
    }
}

dto! {
    pub struct OrganizePlan {
        pub id: String,
        pub source: String,
        pub mode: String,
        pub items: Vec<OrganizePlanItem>,
        pub skipped: Vec<OrganizeSkip>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    pub struct OrganizeRunOutcome {
        pub run: Option<String>,
        pub moved: f64,
        pub bytes: f64,
        pub failed: Vec<OrganizeSkip>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    pub struct OrganizeUndoOutcome {
        pub restored: f64,
        pub conflicts: Vec<OrganizeSkip>,
        pub dirs: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    pub struct OrganizeJunkItem {
        pub path: String,
        pub name: String,
        pub kind: String,
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub target: Option<String>,
    }
}

dto! {
    pub struct OrganizeJunk {
        pub indexed: bool,
        pub items: Vec<OrganizeJunkItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub truncated: Option<bool>,
    }
}
