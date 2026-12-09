use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const FORMAT: &str = "orrery-prefs";
pub const VERSION: u32 = 1;
pub const MAX_KEYS: usize = 5000;
pub const MAX_TOTAL: usize = 32 * 1024 * 1024;
pub const MAX_VALUE: usize = 4 * 1024 * 1024;
pub const PREFIX: &str = "ccm.";
pub const PAGE_MARKER: &str = "ccm-shell.webstorage-imported";

const SECRET_WORDS: &[&str] = &["token", "secret", "passw", "pwd", "apikey", "api-key", "api_key", "privatekey", "private-key", "private_key", "auth", "cookie", "credential", "bearer"];
const SECRET_ALLOWED: &[&str] = &["ccm.backup.tokenReminder", "ccm.secretGuard"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Imported {
    pub from: String,
    pub at: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub rev: u64,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported: Option<Imported>,
    #[serde(default)]
    pub values: BTreeMap<String, String>,
    #[serde(default)]
    pub revs: BTreeMap<String, u64>,
    #[serde(default)]
    pub tombstones: BTreeMap<String, String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Doc {
    fn default() -> Self {
        Doc {
            format: FORMAT.into(),
            version: VERSION,
            rev: 0,
            updated_at: String::new(),
            imported: None,
            values: BTreeMap::new(),
            revs: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            extra: Map::new(),
        }
    }
}

impl Doc {
    pub fn total_bytes(&self) -> usize {
        self.values.iter().map(|(k, v)| k.len() + v.len()).sum()
    }

    pub fn key_rev(&self, key: &str) -> u64 {
        self.revs.get(key).copied().unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    NotPref,
    Secret,
    TooBig,
    TooMany,
    TotalTooBig,
}

pub fn is_secret_key(key: &str) -> bool {
    if SECRET_ALLOWED.contains(&key) {
        return false;
    }
    let lower = key.to_ascii_lowercase();
    SECRET_WORDS.iter().any(|w| lower.contains(w))
}

pub fn check_key(key: &str) -> Result<(), Reject> {
    if !key.starts_with(PREFIX) || key.len() == PREFIX.len() || key == PAGE_MARKER {
        return Err(Reject::NotPref);
    }
    if is_secret_key(key) {
        return Err(Reject::Secret);
    }
    Ok(())
}

pub fn check_set(doc: &Doc, key: &str, value: &str) -> Result<(), Reject> {
    check_key(key)?;
    if value.len() > MAX_VALUE {
        return Err(Reject::TooBig);
    }
    let old = doc.values.get(key);
    if old.is_none() && doc.values.len() >= MAX_KEYS {
        return Err(Reject::TooMany);
    }
    let old_len = old.map_or(0, |v| key.len() + v.len());
    if doc.total_bytes() - old_len + key.len() + value.len() > MAX_TOTAL {
        return Err(Reject::TotalTooBig);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_ccm_keys_that_are_not_secrets_pass() {
        assert_eq!(check_key("ccm.theme"), Ok(()));
        assert_eq!(check_key("ccm.backup.tokenReminder"), Ok(()));
        assert_eq!(check_key("ccm.github.token"), Err(Reject::Secret));
        assert_eq!(check_key("ccm.relay.AuthKey"), Err(Reject::Secret));
        assert_eq!(check_key("theme"), Err(Reject::NotPref));
        assert_eq!(check_key("ccm."), Err(Reject::NotPref));
        assert_eq!(check_key(PAGE_MARKER), Err(Reject::NotPref));
        assert_eq!(check_key("ccm-shell.prefsRevs"), Err(Reject::NotPref));
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        let text = r#"{"format":"orrery-prefs","version":1,"rev":3,"values":{"ccm.a":"1"},"revs":{"ccm.a":3},"tombstones":{},"future":{"x":1}}"#;
        let doc: Doc = serde_json::from_str(text).unwrap();
        assert_eq!(doc.extra.get("future"), Some(&serde_json::json!({"x": 1})));
        let back = serde_json::to_string(&doc).unwrap();
        assert!(back.contains("\"future\":{\"x\":1}"));
    }
}
