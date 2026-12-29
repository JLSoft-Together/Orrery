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
        pub updated_at: u64,
    }
}

dto! {
    pub struct PromptDraft {
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        pub id: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        pub title: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        pub body: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        pub scope: Nullable<String>,
    }
}

dto! {
    #[serde(tag = "op", rename_all = "camelCase")]
    pub enum PromptsOp {
        Upsert { item: PromptDraft },
        Delete {
            #[serde(default, skip_serializing_if = "Option::is_none")]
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
        pub version: u64,
        pub items: Vec<PromptItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recovered: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub added: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub skipped: Option<u64>,
    }
}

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
        pub count: u64,
    }
}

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PromptsImportReply {
    Failed(PromptsFail),
    Done(PromptsImported),
}
