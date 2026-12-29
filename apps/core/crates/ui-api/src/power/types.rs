use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct AwakeState {
        pub mode: String,
        pub holding: bool,
        pub reason: String,
        pub agents: f64,
        pub jobs: f64,
        pub release_at: Option<f64>,
    }
}
