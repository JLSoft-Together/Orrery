use crate::git::fwd::dto;
use crate::lenient::Nullable;
use serde::{Deserialize, Serialize};
use serde_json::Value;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct PromptItem {
        pub id: String,
        pub title: String,
        pub body: String,
        pub scope: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub updated_at: u64,
    }
}

dto! {
    pub struct PromptDraft {
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "string | null"))]
        pub id: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "string | null"))]
        pub title: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "string | null"))]
        pub body: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "string | null"))]
        pub scope: Nullable<String>,
    }
}

dto! {
    #[serde(tag = "op", rename_all = "camelCase")]
    pub enum PromptsOp {
        Upsert { item: PromptDraft },
        Delete {
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(optional))]
            id: Option<String>,
        },
        Reorder { ids: Vec<String> },
        Import { items: Vec<Value> },
    }
}

dto! {
    pub struct PromptsFail {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    pub struct PromptsOk {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub version: u64,
        pub items: Vec<PromptItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub recovered: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub added: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub skipped: Option<u64>,
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PromptsReply {
    Failed(PromptsFail),
    Done(PromptsOk),
}

dto! {
    pub struct PromptsExported {
        pub ok: bool,
        pub file: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub count: u64,
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PromptsExportReply {
    Failed(PromptsFail),
    Done(PromptsExported),
}

dto! {
    pub struct PromptsImported {
        pub ok: bool,
        pub data: Value,
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PromptsImportReply {
    Failed(PromptsFail),
    Done(PromptsImported),
}
