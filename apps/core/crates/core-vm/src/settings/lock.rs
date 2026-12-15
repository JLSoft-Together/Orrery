use serde::Serialize;

use super::registry::{page_visible, SettingsEnv};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageLock {
    pub reason_key: &'static str,
    pub action_key: &'static str,
    pub target: &'static str,
}

fn lock_of(page: &str) -> Option<PageLock> {
    match page {
        "remote" => Some(PageLock { reason_key: "v117set.lock.remote.reason", action_key: "v117set.lock.openGeneral", target: "general" }),
        "devices" => Some(PageLock { reason_key: "v117set.lock.devices.reason", action_key: "v117set.lock.openGeneral", target: "general" }),
        _ => None,
    }
}

pub fn page_lock(page: &str, env: &SettingsEnv) -> Option<PageLock> {
    if page_visible(page, env) {
        return None;
    }
    lock_of(page)
}

pub fn locked_pages<S: AsRef<str>>(pages: &[S], env: &SettingsEnv) -> Vec<String> {
    pages.iter().map(AsRef::as_ref).filter(|p| page_lock(p, env).is_some()).map(str::to_string).collect()
}
