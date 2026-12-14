use crate::git::fwd::dto;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CliAccount {
        pub id: String,
        pub email: Option<String>,
        pub plan: Option<String>,
        pub logged_in: bool,
        pub home_key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional, type = "number"))]
        pub login_expires_at: Option<f64>,
    }
}

dto! {
    pub struct CliAccountGroup {
        pub pick: String,
        pub list: Vec<CliAccount>,
    }
}

dto! {
    pub struct CliAccounts {
        pub claude: CliAccountGroup,
        pub codex: CliAccountGroup,
    }
}

dto! {
    pub struct CliAccountAdded {
        pub id: String,
    }
}

dto! {
    pub struct CliAccountResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}
