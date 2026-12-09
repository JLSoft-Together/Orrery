use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AwakeState {
        pub mode: String,
        pub holding: bool,
        pub reason: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub agents: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub jobs: f64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub release_at: Option<f64>,
    }
}
