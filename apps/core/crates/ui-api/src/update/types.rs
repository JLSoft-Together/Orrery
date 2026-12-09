use crate::git::fwd::dto;

dto! {
    pub struct UpdateAsset {
        pub name: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: f64,
    }
}

dto! {
    pub struct UpdateRelease {
        pub version: String,
        pub name: String,
        pub date: Option<String>,
        pub notes: String,
        pub url: String,
        pub asset: Option<UpdateAsset>,
    }
}

dto! {
    pub struct UpdateProgress {
        #[cfg_attr(test, ts(type = "number"))]
        pub received: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub total: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub bps: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct UpdateState {
        pub current: String,
        pub kind: String,
        pub can_download: bool,
        pub phase: String,
        pub release: Option<UpdateRelease>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub checked_at: Option<f64>,
        pub progress: Option<UpdateProgress>,
        pub error: Option<String>,
        pub auto_check: bool,
        pub skipped: Option<String>,
    }
}
