use super::fwd::dto;
dto! {
    #[serde(rename_all = "camelCase")]
    pub struct GitFail {
        pub ok: bool,
        pub error: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub kept: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub permission: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ran: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
    }
}

dto! {
    pub struct GitOk {
        pub ok: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct SecretHit {
        pub path: String,
        pub line: u64,
        pub kind: String,
        pub masked: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub commit: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct SecretBlock {
        pub ok: bool,
        pub error: String,
        pub hits: Vec<SecretHit>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub skipped: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub truncated: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scan_error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scanned: Option<u64>,
    }
}

macro_rules! reply {
    ($($name:ident($ok:ty)),* $(,)?) => {
        $(
            $crate::git::fwd::dto! {
                #[serde(untagged)]
                pub enum $name {
                    Failed($crate::git::reply::GitFail),
                    Done($ok),
                }
            }
        )*
    };
}

pub(crate) use reply;
