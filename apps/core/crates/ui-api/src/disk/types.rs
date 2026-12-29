use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskDrive {
        pub mount: String,
        pub label: String,
        pub free_bytes: f64,
        pub total_bytes: f64,
        pub level: String,
        pub places: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct DiskState {
        pub warn_gb: f64,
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
        pub free_bytes: f64,
        pub total_bytes: f64,
    }
}
