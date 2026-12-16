use super::pages::SettingsPage;
use core_vm::settings::{PageLock, SettingsEnv, SettingsHit, page_lock, page_visible};

pub use core_vm::settings::flash::FLASH_MS;

pub fn win_env() -> SettingsEnv {
    SettingsEnv {
        terminals: true,
        login_item: true,
        zoom: true,
        awake: true,
        github: true,
        run: true,
        capture: true,
        agent_data: true,
        phone: true,
        telegram: true,
        remote: true,
        devices: true,
        disk: true,
        updater: true,
        backup: true,
        grants: true,
        status_line: true,
        toast: true,
        notify_data: true,
        deepseek: true,
        xml_preview: true,
        bug_report: true,
        desktop: true,
        mac: false,
    }
}

pub fn visible_pages(env: &SettingsEnv) -> Vec<SettingsPage> {
    SettingsPage::ALL.into_iter().filter(|p| page_visible(p.id(), env)).collect()
}

pub fn lock_of(page: SettingsPage, env: &SettingsEnv) -> Option<PageLock> {
    page_lock(page.id(), env)
}

pub fn load_page(raw: Option<&str>, env: &SettingsEnv) -> SettingsPage {
    let page = match raw {
        Some("reminders") => Some(SettingsPage::Notify),
        Some(r) => SettingsPage::parse(r),
        None => None,
    };
    page.filter(|p| page_visible(p.id(), env)).unwrap_or(SettingsPage::General)
}

pub fn hit_visible(h: &SettingsHit, env: &SettingsEnv) -> bool {
    page_visible(&h.page, env)
}

pub fn first_hit(hits: &[SettingsHit]) -> Option<&SettingsHit> {
    hits.first()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::settings_reg::{PAGES, entries, search};
    use core_vm::settings::registry::LEGACY_PAGES;

    fn off() -> SettingsEnv {
        SettingsEnv { remote: false, devices: false, ..win_env() }
    }

    #[test]
    fn page_ids_match_core_vm_registry() {
        for p in PAGES.iter().filter(|p| **p != "shortcuts") {
            assert!(core_vm::settings::is_settings_page(p), "{p}");
        }
        assert_eq!(PAGES.iter().filter(|p| **p != "shortcuts").count(), 10);
        for (old, new) in LEGACY_PAGES {
            assert_eq!(SettingsPage::parse(old).map(SettingsPage::id), Some(new), "{old}");
        }
        assert_eq!(SettingsPage::parse("help"), Some(SettingsPage::About));
        assert_eq!(SettingsPage::parse("phone"), Some(SettingsPage::Remote));
        assert_eq!(SettingsPage::parse("telegram"), Some(SettingsPage::Notify));
    }

    #[test]
    fn load_page_handles_legacy_unknown_and_hidden() {
        let env = win_env();
        assert_eq!(load_page(Some("reminders"), &env), SettingsPage::Notify);
        assert_eq!(load_page(Some("deepseek"), &env), SettingsPage::Integrations);
        assert_eq!(load_page(Some("zzz"), &env), SettingsPage::General);
        assert_eq!(load_page(None, &env), SettingsPage::General);
        assert_eq!(load_page(Some("remote"), &off()), SettingsPage::General);
        assert_eq!(load_page(Some("remote"), &env), SettingsPage::Remote);
    }

    #[test]
    fn env_hides_and_locks_remote_and_devices() {
        assert_eq!(visible_pages(&win_env()).len(), 11);
        let pages = visible_pages(&off());
        assert!(!pages.contains(&SettingsPage::Remote) && !pages.contains(&SettingsPage::Devices));
        assert_eq!(pages.len(), 9);
        let lock = lock_of(SettingsPage::Remote, &off()).unwrap();
        assert_eq!(lock.reason_key, "v117set.lock.remote.reason");
        assert_eq!(lock.target, "general");
        assert!(lock_of(SettingsPage::Devices, &off()).is_some());
        assert!(lock_of(SettingsPage::General, &off()).is_none());
        assert!(lock_of(SettingsPage::Remote, &win_env()).is_none());
        let only_devices = SettingsEnv { remote: false, devices: true, ..win_env() };
        assert!(lock_of(SettingsPage::Devices, &only_devices).is_none());
        assert!(lock_of(SettingsPage::Remote, &only_devices).is_some());
    }

    #[test]
    fn search_hits_respect_page_lock_and_first_hit_is_ranked_first() {
        let label = |k: &str| k.to_owned();
        let hits = search("adb", &win_env(), &label);
        assert!(hits.iter().any(|h| h.page == "devices"));
        let hidden = search("adb", &off(), &label);
        assert!(hidden.iter().all(|h| h.page != "devices" && hit_visible(h, &off())));
        assert_eq!(first_hit(&hits).map(|h| h.id.as_str()), hits.first().map(|h| h.id.as_str()));
        assert!(first_hit(&[]).is_none());
    }

    #[test]
    fn search_folds_vietnamese_and_skips_empty() {
        let key = entries().iter().find(|e| e.id == "loginItem").map(|e| e.label_key.clone()).unwrap();
        let vi = |k: &str| if k == key { "Mở cùng hệ điều hành".to_owned() } else { k.to_owned() };
        assert!(search("  ", &win_env(), &vi).is_empty());
        let a: Vec<_> = search("hệ điều hành", &win_env(), &vi).into_iter().map(|h| h.id).collect();
        let b: Vec<_> = search("he dieu hanh", &win_env(), &vi).into_iter().map(|h| h.id).collect();
        assert_eq!(a, b);
        assert_eq!(a.first().map(String::as_str), Some("loginItem"));
    }

    #[test]
    fn entries_are_unique_and_flash_is_1400() {
        let mut ids: Vec<&str> = entries().iter().map(|e| e.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries().len());
        assert_eq!(FLASH_MS, 1400);
    }
}
