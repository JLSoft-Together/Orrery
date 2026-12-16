use super::fold::{fold, matches};

pub const PAGES: [&str; 11] = ["general", "appearance", "workspace", "notify", "remote", "devices", "accounts", "integrations", "data", "about", "shortcuts"];

pub const ALIASES: [(&str, &str); 10] = [
    ("help", "about"),
    ("phone", "remote"),
    ("editor", "workspace"),
    ("telegram", "notify"),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: &'static str,
    pub page: &'static str,
    pub label: &'static str,
    pub words: &'static str,
}

const fn e(id: &'static str, page: &'static str, label: &'static str, words: &'static str) -> Entry {
    Entry { id, page, label, words }
}

pub const INDEX: [Entry; 30] = [
    e("language", "general", "settings.language", "language ngon ngu locale tieng viet english"),
    e("defaultAgent", "general", "settings.defaultAgent", "agent claude codex mac dinh default"),
    e("loginItem", "general", "set.general.login", "login startup khoi dong cung he dieu hanh"),
    e("awake", "general", "set.general.awake", "awake sleep thuc ngu keep"),
    e("theme", "appearance", "settings.theme", "theme giao dien mau dark light galaxy"),
    e("termFont", "appearance", "settings.termFont", "font chu terminal size co chu"),
    e("density", "appearance", "set.appearance.rail", "rail density mat do compact"),
    e("secretGuard", "workspace", "set.workspace.secretGuard", "secret guard bao mat commit"),
    e("prompts", "workspace", "set.workspace.prompts", "prompt luu saved"),
    e("queueAuto", "workspace", "set.workspace.queueAuto", "queue hang doi auto fill"),
    e("shortcuts", "shortcuts", "settings.page.shortcuts", "shortcut phim tat keyboard"),
    e("notifications", "notify", "settings.notifications", "notification thong bao toast"),
    e("clashToast", "notify", "set.notify.clash", "clash trung file"),
    e("telegram", "notify", "set.tele.title", "telegram bot tin nhan"),
    e("phone", "notify", "set.notify.phone", "phone dien thoai ntfy discord push"),
    e("remote", "remote", "set.remote.enable", "remote dien thoai phone ghep pair"),
    e("remoteDevices", "remote", "set.remote.devices", "thu hoi revoke phone thiet bi"),
    e("devices", "devices", "set.devices.adb", "adb android thiet bi device emulator"),
    e("accounts", "accounts", "settings.page.accounts", "account tai khoan dang nhap login"),
    e("github", "integrations", "set.int.github", "github token tai khoan"),
    e("deepseek", "integrations", "set.int.deepseek", "deepseek cli"),
    e("capture", "integrations", "set.int.capture", "capture chup anh screenshot thu muc"),
    e("backup", "data", "set.data.backup", "backup sao luu xuat export"),
    e("agentData", "data", "set.data.agent", "agent data du lieu claude codex dung luong"),
    e("access", "data", "set.data.access", "access quyen grant full sensitive"),
    e("disk", "data", "set.data.disk", "disk o dia dung luong"),
    e("version", "about", "settings.about.version", "version phien ban"),
    e("update", "about", "set.about.update", "update cap nhat ban moi"),
    e("diagnostics", "about", "set.about.diag", "diagnostics chan doan log"),
    e("license", "about", "settings.help.license", "license giay phep"),
];

pub fn search<'a>(query: &str, label_of: impl Fn(&Entry) -> String) -> Vec<&'a Entry> {
    let q = fold(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    INDEX.iter().filter(|en| matches(&q, &fold(&format!("{} {} {}", label_of(en), en.words, en.page)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_pages_plus_shortcuts_and_aliases_resolve() {
        assert_eq!(PAGES.len(), 11);
        assert_eq!(resolve("telegram"), Some("notify"));
        assert_eq!(resolve("editor"), Some("workspace"));
        assert_eq!(resolve("disk"), Some("data"));
        assert_eq!(resolve("about"), Some("about"));
        assert_eq!(resolve("office"), None);
        assert!(REMOVED.iter().all(|r| resolve(r).is_none()));
        assert!(INDEX.iter().all(|e| PAGES.contains(&e.page)));
    }

    #[test]
    fn search_folds_vietnamese() {
        let label = |e: &Entry| if e.id == "loginItem" { "Mở cùng hệ điều hành".to_owned() } else { e.label.to_owned() };
        let a: Vec<_> = search("đăng nhập", label).iter().map(|e| e.id).collect();
        let b: Vec<_> = search("dang nhap", label).iter().map(|e| e.id).collect();
        assert_eq!(a, b);
        assert!(a.contains(&"accounts"));
        assert_eq!(search("he dieu hanh", label)[0].id, "loginItem");
        assert!(search("  ", label).is_empty());
    }
}
