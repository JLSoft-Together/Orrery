use serde::{Deserialize, Serialize};

pub const SETTINGS_PAGES: [&str; 11] = ["general", "appearance", "workspace", "notify", "telegram", "remote", "devices", "accounts", "integrations", "data", "about"];

pub const LEGACY_PAGES: [(&str, &str); 5] = [("editor", "workspace"), ("github", "integrations"), ("deepseek", "integrations"), ("access", "data"), ("disk", "data")];

pub const PAGE_KEY: &str = "ccm.settings.page";
const LEGACY_REMINDERS: &str = "reminders";

pub fn is_settings_page(v: &str) -> bool {
    SETTINGS_PAGES.contains(&v)
}

pub fn resolve_page(v: Option<&str>) -> Option<&'static str> {
    let v = v?;
    if let Some(p) = SETTINGS_PAGES.iter().find(|p| **p == v) {
        return Some(p);
    }
    LEGACY_PAGES.iter().find(|(k, _)| *k == v).map(|(_, p)| *p)
}

pub fn load_page(raw: Option<&str>) -> &'static str {
    if raw == Some(LEGACY_REMINDERS) {
        return "notify";
    }
    resolve_page(raw).unwrap_or("general")
}

pub fn take_legacy_reminders(raw: Option<&str>) -> Option<&'static str> {
    (raw == Some(LEGACY_REMINDERS)).then_some("notify")
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SettingsEnv {
    pub terminals: bool,
    pub mac: bool,
    pub login_item: bool,
    pub zoom: bool,
    pub awake: bool,
    pub github: bool,
    pub run: bool,
    pub capture: bool,
    pub agent_data: bool,
    pub phone: bool,
    pub telegram: bool,
    pub remote: bool,
    pub devices: bool,
    pub disk: bool,
    pub updater: bool,
    pub backup: bool,
    pub grants: bool,
    pub status_line: bool,
    pub toast: bool,
    pub notify_data: bool,
    pub deepseek: bool,
    pub xml_preview: bool,
    pub bug_report: bool,
    pub desktop: bool,
}

impl SettingsEnv {
    pub fn has(&self, key: &str) -> bool {
        match key {
            "terminals" => self.terminals,
            "mac" => self.mac,
            "loginItem" => self.login_item,
            "zoom" => self.zoom,
            "awake" => self.awake,
            "github" => self.github,
            "run" => self.run,
            "capture" => self.capture,
            "agentData" => self.agent_data,
            "phone" => self.phone,
            "telegram" => self.telegram,
            "remote" => self.remote,
            "devices" => self.devices,
            "disk" => self.disk,
            "updater" => self.updater,
            "backup" => self.backup,
            "grants" => self.grants,
            "statusLine" => self.status_line,
            "toast" => self.toast,
            "notifyData" => self.notify_data,
            "deepseek" => self.deepseek,
            "xmlPreview" => self.xml_preview,
            "bugReport" => self.bug_report,
            "desktop" => self.desktop,
            _ => false,
        }
    }
}

fn page_needs(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "telegram" => Some(&["telegram"]),
        "remote" => Some(&["remote"]),
        "devices" => Some(&["devices", "remote"]),
        _ => None,
    }
}

pub fn page_visible(page: &str, env: &SettingsEnv) -> bool {
    page_needs(page).is_none_or(|need| need.iter().any(|k| env.has(k)))
}

pub fn page_available(page: &str, env: &SettingsEnv) -> bool {
    page_visible(page, env)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsEntry {
    pub page: String,
    pub id: String,
    pub label_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotifyRow {
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_app: Option<&'static str>,
}

pub const NOTIFY_ROWS: [NotifyRow; 10] = [
    NotifyRow { kind: "waiting", in_app: Some("notifyWaiting") },
    NotifyRow { kind: "done", in_app: Some("notifyDone") },
    NotifyRow { kind: "stuck", in_app: Some("notifyStuck") },
    NotifyRow { kind: "loop", in_app: Some("notifyLoop") },
    NotifyRow { kind: "context", in_app: Some("notifyContext") },
    NotifyRow { kind: "limit", in_app: Some("notifyLimit") },
    NotifyRow { kind: "job", in_app: None },
    NotifyRow { kind: "idle", in_app: None },
    NotifyRow { kind: "sensitive", in_app: None },
    NotifyRow { kind: "disk", in_app: None },
];

fn raw_entries(mac: bool) -> Vec<SettingsEntry> {
    let mut rows = super::entries_data::head(mac);
    for r in NOTIFY_ROWS {
        rows.push(SettingsEntry {
            page: "notify".into(),
            id: format!("event-{}", r.kind),
            label_key: format!("settingsV79.events.{}", r.kind),
            hint_key: Some(format!("settings.toastKind.{}", r.kind)),
            needs: if r.in_app.is_some() { None } else { Some("toast".into()) },
        });
    }
    rows.extend(super::entries_data::tail());
    rows
}

pub fn entries(mac: bool) -> Vec<SettingsEntry> {
    raw_entries(mac)
        .into_iter()
        .map(|mut e| {
            e.page = resolve_page(Some(&e.page)).unwrap_or("general").to_string();
            e
        })
        .collect()
}

fn next_page_of(id: &str) -> Option<&'static str> {
    match id {
        "clickMenu" | "menuToast" | "dim" | "compactAuto" | "agentShim" => Some("workspace"),
        _ => None,
    }
}

pub fn next_entries(mac: bool) -> Vec<SettingsEntry> {
    let mut out: Vec<SettingsEntry> = entries(mac)
        .into_iter()
        .filter(|e| !(e.page == "appearance" && matches!(e.id.as_str(), "stars" | "starsPanels" | "starsFx")))
        .map(|mut e| {
            if let Some(p) = next_page_of(&e.id) {
                e.page = p.into();
            }
            e
        })
        .collect();
    out.extend(super::entries_data::next_extra());
    out
}
