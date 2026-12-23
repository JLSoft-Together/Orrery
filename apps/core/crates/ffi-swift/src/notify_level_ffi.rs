use std::collections::HashMap;
use std::sync::Arc;

use core_vm::notify::level::{level_allows, level_for, parse_levels, with_level, NotifyLevel};

use crate::handle::CoreHandle;

fn level_name(l: NotifyLevel) -> &'static str {
    match l {
        NotifyLevel::All => "all",
        NotifyLevel::Waiting => "waiting",
        NotifyLevel::Off => "off",
    }
}

#[uniffi::export]
pub fn notify_levels_load(core: Arc<CoreHandle>) -> Option<String> {
    host_core::facade::notify_levels_get(core.host()).map(Option::unwrap_or_default)
}

#[uniffi::export]
pub fn notify_levels_save(core: Arc<CoreHandle>, raw: String) -> bool {
    host_core::facade::notify_levels_set(core.host(), &raw)
}

#[uniffi::export]
pub fn app_flags_save(core: Arc<CoreHandle>, flags: HashMap<String, bool>) -> bool {
    host_core::facade::app_flags_set(core.host(), &flags.into_iter().collect::<Vec<_>>())
}

#[uniffi::export]
pub fn shell_notice_title(core: Arc<CoreHandle>, command: String, code: i64, ms: u64) -> String {
    host_core::facade::shell_notice_title(core.host(), &command, code, ms)
}

#[uniffi::export]
pub fn notify_level_for(raw: Option<String>, cwd: Option<String>) -> String {
    let map = parse_levels(raw.as_deref());
    level_name(level_for(&map, cwd.as_deref())).to_owned()
}

#[uniffi::export]
pub fn notify_level_set(raw: Option<String>, root: String, level: String) -> String {
    let map = parse_levels(raw.as_deref());
    let level = NotifyLevel::parse(&level).unwrap_or(NotifyLevel::All);
    serde_json::to_string(&with_level(&map, &root, level)).unwrap_or_else(|_| "{}".to_owned())
}

#[uniffi::export]
pub fn notify_level_allows(raw: Option<String>, cwd: Option<String>, kind: String) -> bool {
    let map = parse_levels(raw.as_deref());
    level_allows(level_for(&map, cwd.as_deref()), &kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Option<String> {
        Some(v.to_owned())
    }

    #[test]
    fn set_then_longest_root_wins() {
        let raw = notify_level_set(None, "/W/App".into(), "waiting".into());
        let raw = notify_level_set(Some(raw), "/w/app/sub".into(), "off".into());
        assert_eq!(notify_level_for(Some(raw.clone()), s("/w/app/x")), "waiting");
        assert_eq!(notify_level_for(Some(raw.clone()), s("/w/app/sub/y")), "off");
        assert_eq!(notify_level_for(Some(raw), s("/w/other")), "all");
    }

    #[test]
    fn all_removes_entry_and_bad_input_is_all() {
        let raw = notify_level_set(None, "/w/app".into(), "off".into());
        let raw = notify_level_set(Some(raw), "/w/app".into(), "all".into());
        assert_eq!(raw, "{}");
        assert_eq!(notify_level_for(s("not json"), s("/w/app")), "all");
        assert_eq!(notify_level_for(None, None), "all");
    }

    #[test]
    fn allows_follows_level() {
        let raw = notify_level_set(None, "/w/app".into(), "waiting".into());
        assert!(notify_level_allows(Some(raw.clone()), s("/w/app"), "waiting".into()));
        assert!(!notify_level_allows(Some(raw.clone()), s("/w/app"), "done".into()));
        let off = notify_level_set(Some(raw), "/w/app".into(), "off".into());
        assert!(!notify_level_allows(Some(off), s("/w/app"), "waiting".into()));
        assert!(notify_level_allows(None, s("/w/app"), "done".into()));
        let off = notify_level_set(None, "/w/app".into(), "off".into());
        assert!(notify_level_allows(Some(off), s("/w/app"), "security".into()));
    }
}
