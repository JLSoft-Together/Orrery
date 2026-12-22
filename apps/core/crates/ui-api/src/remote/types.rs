use crate::git::fwd::dto;
use serde_json::Value;

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemotePairing {
        pub exp: f64,
        pub relay: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteDevice {
        pub device_id: String,
        pub name: String,
        pub original_name: String,
        pub alias: String,
        pub platform: String,
        pub paired_at: f64,
        pub last_seen: f64,
        pub state: String,
        pub push: String,
        pub push_on: bool,
        pub push_content: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub push_content_ready: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub push_content_phone: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub push_content_blocked: Option<bool>,
        pub role: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub app_version: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub app_build: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub model: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub os: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub paired_via: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub adb_serial_hash: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub via: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub revoking: Option<bool>,
    }
}

dto! {
    pub struct RemoteInstallFetched {
        pub ip: String,
        pub at: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteStatus {
        pub enabled: bool,
        pub listening: bool,
        pub running: bool,
        pub addresses: Vec<String>,
        pub port: f64,
        pub relay: String,
        pub relay_detail: String,
        pub relay_url: String,
        pub relay_registered: bool,
        pub keep_awake: bool,
        pub machine: String,
        pub name: String,
        pub pairing: Option<RemotePairing>,
        pub pair_ended: Option<String>,
        pub devices: Vec<RemoteDevice>,
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub guard_rev: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub guest_rev: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub install_fetched: Option<RemoteInstallFetched>,
    }
}

dto! {
    pub struct RemotePairStart {
        pub qr: String,
        pub exp: f64,
        pub relay: bool,
        pub lan: f64,
        pub via: String,
    }
}

dto! {
    pub struct RemoteLanProbe {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub ms: Option<f64>,
    }
}

dto! {
    pub struct RemoteRelayProbe {
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub ms: Option<f64>,
    }
}

dto! {
    pub struct RemotePushProbe {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    pub struct RemoteCheck {
        pub lan: RemoteLanProbe,
        pub relay: RemoteRelayProbe,
        pub push: RemotePushProbe,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteRelayStatus {
        pub state: String,
        pub update_available: bool,
        pub has_token: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub via: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub account: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub warning: Option<String>,
    }
}

dto! {
    pub struct RemoteRelayAccount {
        pub id: String,
        pub name: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteRelayOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub warning: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub accounts: Option<Vec<RemoteRelayAccount>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub link: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub worker_deleted: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemotePushStatus {
        pub configured: bool,
        pub tokens: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub project_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub sent: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub project_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub on: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub content: Option<bool>,
    }
}

dto! {
    pub struct RemoteGuardBlock {
        pub key: String,
        pub source: String,
        pub why: String,
        pub count: f64,
        pub at: f64,
        pub until: Option<f64>,
        pub level: f64,
    }
}

dto! {
    pub struct RemoteGuardState {
        pub blocked: Vec<RemoteGuardBlock>,
        pub trusted: Vec<String>,
        pub log: Vec<Value>,
        pub rev: f64,
    }
}

dto! {
    pub struct RemoteGuardOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub state: Option<RemoteGuardState>,
    }
}

dto! {
    pub struct RemoteGuestLink {
        pub id: String,
        pub panes: Vec<String>,
        pub exp: f64,
        pub created: f64,
        pub used: bool,
        pub live: bool,
    }
}

dto! {
    pub struct RemoteGuestOutcome {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        pub links: Vec<RemoteGuestLink>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub exp: Option<f64>,
    }
}

dto! {
    pub struct RemoteApkFile {
        pub path: String,
        pub name: String,
        pub size: f64,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct RemoteInstall {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub apk: Option<RemoteApkFile>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub source: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub version: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub missing: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub suggested: Option<RemoteApkFile>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub running: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub fetching: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub page: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub exp: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub port: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub addresses: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub armed: Option<bool>,
    }
}
