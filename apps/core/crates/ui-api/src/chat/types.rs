use crate::git::fwd::dto;
use serde_json::Value;

dto! {
    pub struct ChatReply {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ok: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub saved: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sent: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub text: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub project: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cut: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub commits: Option<Value>,
    }
}
