use crate::git::fwd::dto;

dto! {
    pub struct PtyEndpoint {
        pub url: String,
        pub protocol: String,
    }
}
