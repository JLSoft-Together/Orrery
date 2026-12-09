use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskDrive {
        pub mount: String,
        pub label: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub free_bytes: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub total_bytes: f64,
        pub level: String,
        pub places: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskState {
        #[cfg_attr(test, ts(type = "number"))]
        pub warn_gb: f64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub at: Option<f64>,
        pub drives: Vec<DiskDrive>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskAlert {
        #[serde(rename = "type")]
        pub kind: String,
        pub label: String,
        pub level: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub free_bytes: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub total_bytes: f64,
    }
}
