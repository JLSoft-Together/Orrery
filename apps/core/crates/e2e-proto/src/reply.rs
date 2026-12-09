use crate::error::ErrorBody;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reply {
    pub id: u64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<ErrorBody>,
}

impl Reply {
    pub fn ok(id: u64, result: Value) -> Reply {
        Reply { id, ok: true, result: Some(result), error: None }
    }

    pub fn err(id: u64, error: ErrorBody) -> Reply {
        Reply { id, ok: false, result: None, error: Some(error) }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event: String,
    pub seq: u64,
    pub t: u64,
}
