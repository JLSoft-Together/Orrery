use std::sync::OnceLock;

use core_instance::compat::RELEASE_ID;

use crate::config::LINK_SCHEME;

pub const DATA_DIR_NAME: &str = "ccm";
pub const KEYRING_SERVICE: &str = "Orrery";
pub const AUTOSTART_NAME: &str = "Orrery";
pub const PREVIEW_APP_ID: &str = "dev.ccm.monitor.preview";
pub const DEV_APP_ID: &str = "dev.ccm.orrery.shell.dev";
pub const VERSION_JSON: &str = include_str!("../../../version.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    Tauri,
    Preview,
    Stable,
}

pub const ALL: [Channel; 3] = [Channel::Tauri, Channel::Preview, Channel::Stable];

impl Channel {
    pub fn parse(text: &str) -> Option<Channel> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tauri" => Some(Channel::Tauri),
            "preview" => Some(Channel::Preview),
            "stable" | "release" => Some(Channel::Stable),
            _ => None,
        }
    }

    pub fn current() -> Channel {
        from_build(option_env!("ORRERY_CHANNEL").or(channel_of(VERSION_JSON).as_deref()))
    }

    pub fn id(self) -> &'static str {
        match self {
            Channel::Tauri => "tauri",
            Channel::Preview => "preview",
            Channel::Stable => "stable",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Channel::Preview => "Orrery Preview",
            _ => "Orrery",
        }
    }

    pub fn app_id(self) -> &'static str {
        match self {
            Channel::Preview => PREVIEW_APP_ID,
            _ => RELEASE_ID,
        }
    }

    pub fn aumid(self) -> &'static str {
        self.app_id()
    }

    pub fn bundle_dir(self) -> &'static str {
        match self {
            Channel::Preview => "Orrery Preview.app",
            _ => "Orrery.app",
        }
    }

    pub fn exe_stem(self) -> &'static str {
        match self {
            Channel::Preview => "Orrery Preview",
            _ => "Orrery",
        }
    }

    pub fn feed(self) -> Option<&'static str> {
        match self {
            Channel::Tauri => None,
            Channel::Preview => Some("feed-preview"),
            Channel::Stable => Some("feed-stable"),
        }
    }

    pub fn is_native(self) -> bool {
        self != Channel::Tauri
    }
}

pub fn from_build(value: Option<&str>) -> Channel {
    value.and_then(Channel::parse).unwrap_or(Channel::Stable)
}

pub fn app_id_for(channel: Channel, debug: bool) -> &'static str {
    if debug {
        DEV_APP_ID
    } else {
        channel.app_id()
    }
}

pub fn current_app_id() -> &'static str {
    app_id_for(Channel::current(), cfg!(debug_assertions))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedIdentity {
    pub data_dir_name: &'static str,
    pub keyring_service: &'static str,
    pub link_scheme: &'static str,
    pub autostart_name: &'static str,
    pub legacy_app_id: &'static str,
}

pub fn shared_identity(_channel: Channel) -> SharedIdentity {
    SharedIdentity { data_dir_name: DATA_DIR_NAME, keyring_service: KEYRING_SERVICE, link_scheme: LINK_SCHEME, autostart_name: AUTOSTART_NAME, legacy_app_id: RELEASE_ID }
}

pub fn version() -> &'static str {
    static V: OnceLock<String> = OnceLock::new();
    V.get_or_init(|| version_of(VERSION_JSON).unwrap_or_else(|| "0.0.0".to_owned()))
}

pub fn version_of(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v.get("version")?.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

pub fn channel_of(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v.get("channel")?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests;
