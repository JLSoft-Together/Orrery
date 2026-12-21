use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const NOTIFY_LEVELS: [&str; 3] = ["all", "waiting", "off"];
const WAITING_KINDS: [&str; 3] = ["waiting", "reminder", "job"];
const ALWAYS_KIND: &str = "security";
const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotifyLevel {
    All,
    Waiting,
    Off,
}

impl NotifyLevel {
    pub fn parse(s: &str) -> Option<NotifyLevel> {
        match s {
            "all" => Some(NotifyLevel::All),
            "waiting" => Some(NotifyLevel::Waiting),
            "off" => Some(NotifyLevel::Off),
            _ => None,
        }
    }
}

pub type LevelMap = BTreeMap<String, NotifyLevel>;

pub fn root_key(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    slashed.trim_end_matches('/').to_lowercase()
}

pub fn level_for(map: &LevelMap, cwd: Option<&str>) -> NotifyLevel {
    let Some(cwd) = cwd.filter(|c| !c.is_empty()) else {
        return NotifyLevel::All;
    };
    let dir = root_key(cwd);
    let mut best: Option<&String> = None;
    for root in map.keys() {
        let hit = dir == *root || dir.strip_prefix(root.as_str()).is_some_and(|r| r.starts_with('/'));
        if hit && best.is_none_or(|b| root.encode_utf16().count() > b.encode_utf16().count()) {
            best = Some(root);
        }
    }
    best.and_then(|b| map.get(b)).copied().unwrap_or(NotifyLevel::All)
}

pub fn level_allows(level: NotifyLevel, kind: &str) -> bool {
    if kind == ALWAYS_KIND {
        return true;
    }
    match level {
        NotifyLevel::All => true,
        NotifyLevel::Off => false,
        NotifyLevel::Waiting => WAITING_KINDS.contains(&kind),
    }
}

pub fn with_level(map: &LevelMap, root: &str, level: NotifyLevel) -> LevelMap {
    let key = root_key(root);
    let mut next = map.clone();
    if level == NotifyLevel::All {
        next.remove(&key);
    } else {
        next.insert(key, level);
    }
    next
}

pub fn parse_levels(raw: Option<&str>) -> LevelMap {
    let Some(Value::Object(o)) = raw.filter(|r| !r.is_empty()).and_then(|r| serde_json::from_str::<Value>(r).ok()) else {
        return LevelMap::new();
    };
    o.iter()
        .filter_map(|(k, v)| NotifyLevel::parse(v.as_str()?).filter(|l| *l != NotifyLevel::All).map(|l| (k.clone(), l)))
        .take(MAX_ENTRIES)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_passes_at_every_level() {
        for level in [NotifyLevel::All, NotifyLevel::Waiting, NotifyLevel::Off] {
            assert!(level_allows(level, "security"));
        }
        assert!(!level_allows(NotifyLevel::Off, "waiting"));
        assert!(!level_allows(NotifyLevel::Waiting, "done"));
    }
}
