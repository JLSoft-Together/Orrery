use super::types::{TelegramBrief, TelegramChat, TelegramMember, TelegramQuiet, TelegramState, TelegramStranger, TelegramSummary, TelegramTemplate, TelegramTopic};
use crate::git::fwd::dto;
use crate::lenient::Nullable;

macro_rules! secret_dto {
    ($($item:item)*) => {
        $(
            #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
            #[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
            $item
        )*
    };
}

secret_dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramPatch {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub receiving: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub token: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub include_reply: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub digest: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub waiting: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub done_minutes: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub quiet: Option<TelegramQuiet>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub summary: Option<TelegramSummary>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub alerts: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub pin_status: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub topic_icons: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub big_files: Option<bool>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "number | null"))]
        pub api_id: Nullable<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub api_hash: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub stranger: Option<TelegramStranger>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub members: Option<Vec<TelegramMember>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub brief: Option<TelegramBrief>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub templates: Option<Vec<TelegramTemplate>>,
    }

    #[serde(tag = "action", rename_all = "camelCase")]
    pub enum TelegramUserInput {
        Code { phone: String },
        Signin { code: String },
        Password { password: String },
        Logout,
    }
}

impl std::fmt::Debug for TelegramPatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TelegramPatch(..)")
    }
}

impl std::fmt::Debug for TelegramUserInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TelegramUserInput(..)")
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramRouteInput {
        pub project: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub link: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub chat_id: Option<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "number | null"))]
        pub thread_id: Nullable<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub label: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramSessionRouteInput {
        pub session: String,
        pub project: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub link: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub chat_id: Option<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        #[cfg_attr(test, ts(optional, type = "number | null"))]
        pub thread_id: Nullable<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub keep: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramPaneLink {
        pub agent: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub pane: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub terminal: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub cwd: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub preset: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub busy: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramCreateTopicInput {
        pub chat_id: String,
        pub project: String,
        pub name: String,
    }
}

dto! {
    pub struct TelegramFailure {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum TelegramOutcome<T> {
        Failed(TelegramFailure),
        Done(T),
    }
}

dto! {
    pub struct TelegramStateOk {
        pub ok: bool,
        pub state: TelegramState,
    }
}

dto! {
    pub struct TelegramUserOk {
        pub ok: bool,
        pub state: TelegramState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub next: Option<String>,
    }
}

dto! {
    pub struct TelegramTopicOk {
        pub ok: bool,
        pub state: TelegramState,
        pub topic: TelegramTopic,
    }
}

dto! {
    pub struct TelegramTestOk {
        pub ok: bool,
        pub bot: String,
    }
}

dto! {
    pub struct TelegramChatsOk {
        pub ok: bool,
        pub chats: Vec<TelegramChat>,
    }
}
