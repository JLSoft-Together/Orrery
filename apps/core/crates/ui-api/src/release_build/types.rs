use crate::git::fwd::dto;
use crate::release::ReleaseVersion;
use serde_json::{Map, Value};

dto! {
    pub struct PlanRow {
        pub id: String,
        pub status: String,
        pub detail: String,
        pub file: Option<String>,
        pub line: Option<f64>,
        pub params: Map<String, Value>,
    }
}

dto! {
    pub struct PlanNoAds {
        pub name: String,
        pub flavor: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PlanApp {
        pub kind: String,
        pub dir: String,
        pub name: String,
        pub version: ReleaseVersion,
        pub variants: Vec<String>,
        pub no_ads: Option<PlanNoAds>,
        pub rows: Vec<PlanRow>,
        pub green: bool,
    }
}

dto! {
    pub struct ReleasePlan {
        pub ok: bool,
        pub root: String,
        pub apps: Vec<PlanApp>,
        pub at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ReleaseStarted {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub session_id: Option<String>,
    }
}

dto! {
    pub struct EnvIssue {
        pub code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum StartError {
        Code(String),
        Env(EnvIssue),
    }
}

dto! {
    pub struct ReleaseStartFailure {
        pub ok: bool,
        pub error: StartError,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub app: Option<PlanApp>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ReleaseStartOutcome {
        Failed(Box<ReleaseStartFailure>),
        Done(ReleaseStarted),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct InfoPrev {
        pub name: Option<String>,
        pub version_name: Option<String>,
        pub file_size: Option<f64>,
        pub at: Option<f64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ReleaseBuildInfo {
        pub ok: bool,
        pub path: String,
        pub name: String,
        pub kind: String,
        pub size: f64,
        pub sha256: Option<String>,
        pub application_id: Option<String>,
        pub version_name: Option<String>,
        pub version_code: Option<String>,
        pub prev: Option<InfoPrev>,
        pub delta: Option<f64>,
    }
}

dto! {
    pub struct ReviewItem {
        pub app: String,
        pub version: String,
        pub status: String,
        pub since: f64,
        pub at: f64,
        pub source: String,
    }
}

dto! {
    pub struct ReviewList {
        pub ok: bool,
        pub items: Vec<ReviewItem>,
    }
}
