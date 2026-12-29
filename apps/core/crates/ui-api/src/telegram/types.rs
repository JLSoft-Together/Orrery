use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramOwner {
        pub id: f64,
        pub name: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramMember {
        pub id: f64,
        pub name: String,
        pub level: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramStrangerSeen {
        pub id: f64,
        pub name: String,
        pub at: f64,
        pub chat: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramRoute {
        pub project: String,
        pub label: String,
        pub chat_id: String,
        pub thread_id: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub r#where: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub broken: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_sent_at: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_error: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramSessionRoute {
        pub session: String,
        pub name: String,
        pub project: String,
        pub chat_id: String,
        pub thread_id: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub keep: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub r#where: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub broken: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_sent_at: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_error: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramHealth {
        pub last_sent_at: Option<f64>,
        pub last_received_at: Option<f64>,
        pub last_poll_at: Option<f64>,
        pub sent_today: f64,
        pub errors_today: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramBigFiles {
        pub enabled: bool,
        pub api_id: Option<f64>,
        pub has_hash: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramQuiet {
        pub enabled: bool,
        pub from: String,
        pub to: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramSummary {
        pub enabled: bool,
        pub at: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramStranger {
        pub enabled: bool,
        pub text: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramBrief {
        pub morning: bool,
        pub hours: i64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramTemplate {
        pub id: String,
        pub label: String,
        pub text: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramState {
        pub receiving: bool,
        pub owner: Option<TelegramOwner>,
        pub pair_code: Option<String>,
        pub pair_until: Option<f64>,
        pub ignored: f64,
        pub receive_installed: bool,
        pub enabled: bool,
        pub configured: bool,
        pub keychain: bool,
        pub bot: Option<String>,
        pub include_reply: bool,
        pub digest: bool,
        pub waiting: bool,
        pub done_minutes: f64,
        pub routes: Vec<TelegramRoute>,
        pub command_installed: bool,
        pub last_error: Option<String>,
        pub poll_conflict: bool,
        pub quiet: TelegramQuiet,
        pub summary: TelegramSummary,
        pub alerts: bool,
        pub pin_status: bool,
        pub topic_icons: bool,
        pub health: TelegramHealth,
        pub user_account: Option<String>,
        pub big_files: TelegramBigFiles,
        pub session_routes: Vec<TelegramSessionRoute>,
        pub stranger: TelegramStranger,
        pub members: Vec<TelegramMember>,
        pub recent_strangers: Vec<TelegramStrangerSeen>,
        pub brief: TelegramBrief,
        pub templates: Vec<TelegramTemplate>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramTopic {
        pub thread_id: f64,
        pub name: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct TelegramChat {
        pub chat_id: String,
        pub title: String,
        pub is_forum: bool,
        pub bot_admin: bool,
        pub can_manage_topics: bool,
        pub topics: Vec<TelegramTopic>,
    }
}
