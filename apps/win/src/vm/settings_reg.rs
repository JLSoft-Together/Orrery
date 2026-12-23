use core_vm::settings::search::{SettingsHit, search_settings};
use core_vm::settings::{SettingsEntry, SettingsEnv};
use std::sync::OnceLock;

pub const PAGES: [&str; 12] = ["general", "appearance", "workspace", "notify", "telegram", "remote", "devices", "accounts", "integrations", "data", "about", "shortcuts"];

pub const ALIASES: [(&str, &str); 9] = [
    ("help", "about"),
    ("phone", "remote"),
    ("editor", "workspace"),
    ("reminders", "notify"),
    ("github", "integrations"),
    ("deepseek", "integrations"),
    ("access", "data"),
    ("disk", "data"),
    ("backup", "data"),
];

pub const REMOVED: [&str; 2] = ["office", "uiGeneration"];

pub fn resolve(id: &str) -> Option<&'static str> {
    let id = ALIASES.iter().find(|(a, _)| *a == id).map_or(id, |(_, p)| p);
    PAGES.iter().copied().find(|p| *p == id)
}

pub fn entries() -> &'static [SettingsEntry] {
    static ALL: OnceLock<Vec<SettingsEntry>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = core_vm::settings::entries(false);
        all.push(SettingsEntry {
            page: "workspace".into(),
            id: "maxPanes".into(),
            label_key: "set.workspace.maxPanes".into(),
            hint_key: Some("set.workspace.maxPanesHint".into()),
            needs: Some("terminals".into()),
        });
        all
    })
}

pub fn search(query: &str, env: &SettingsEnv, label_of: &dyn Fn(&str) -> String) -> Vec<SettingsHit> {
    search_settings(query, entries(), env, label_of)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_pages_plus_shortcuts_and_aliases_resolve() {
        assert_eq!(PAGES.len(), 12);
        assert_eq!(resolve("telegram"), Some("telegram"));
        assert_eq!(resolve("editor"), Some("workspace"));
        assert_eq!(resolve("disk"), Some("data"));
        assert_eq!(resolve("about"), Some("about"));
        assert_eq!(resolve("office"), None);
        assert!(REMOVED.iter().all(|r| resolve(r).is_none()));
    }

    #[test]
    fn entries_cover_core_registry_on_known_pages() {
        assert!(entries().len() > 100, "{}", entries().len());
        assert!(entries().iter().all(|e| resolve(&e.page).is_some()));
        let mut ids: Vec<&str> = entries().iter().map(|e| e.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries().len());
    }
}
