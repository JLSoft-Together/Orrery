pub mod channels;
pub mod env;
pub mod heal;
pub mod layout;
pub mod link;
pub mod login;
pub mod pick;
pub mod plugins;
pub mod prepare;
pub mod provision;
pub mod remove;
pub mod status;
pub mod store;
pub mod sync;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_fs;

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Provider {
    Claude,
    Codex,
}

impl Provider {
    pub const ALL: [Provider; 2] = [Provider::Claude, Provider::Codex];

    pub fn as_str(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::Codex => "codex",
        }
    }

    pub fn parse(s: &str) -> Option<Provider> {
        match s {
            "claude" => Some(Provider::Claude),
            "codex" => Some(Provider::Codex),
            _ => None,
        }
    }

    pub fn env_var(self) -> &'static str {
        match self {
            Provider::Claude => "CLAUDE_CONFIG_DIR",
            Provider::Codex => "CODEX_HOME",
        }
    }

    fn default_dir_name(self) -> &'static str {
        match self {
            Provider::Claude => ".claude",
            Provider::Codex => ".codex",
        }
    }
}

fn var(k: &str) -> Option<String> {
    std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn user_home() -> PathBuf {
    let h = if cfg!(windows) { var("USERPROFILE").or_else(|| var("HOME")) } else { var("HOME") };
    PathBuf::from(h.unwrap_or_default())
}

pub fn root_from(provider: Provider, env_value: Option<String>, home: &Path) -> PathBuf {
    match env_value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => home.join(provider.default_dir_name()),
    }
}

pub fn default_root(provider: Provider) -> PathBuf {
    root_from(provider, var(provider.env_var()), &user_home())
}

pub fn data_dir_from_env() -> PathBuf {
    var("CCM_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| crate::util::default_data_dir(&user_home()))
}

pub fn accounts_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("accounts")
}

pub fn valid_id(id: &str) -> bool {
    id.len() == store::ID_LEN && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

pub fn account_dir(accounts: &Path, provider: Provider, id: &str) -> Option<PathBuf> {
    valid_id(id).then(|| accounts.join(provider.as_str()).join(id))
}

pub fn home_path(accounts: &Path, provider: Provider, id: &str) -> Option<PathBuf> {
    account_dir(accounts, provider, id).map(|d| d.join("home"))
}

pub fn id_of_home(home: &Path) -> Option<String> {
    let id = home.parent()?.file_name()?.to_str()?;
    valid_id(id).then(|| id.to_string())
}
