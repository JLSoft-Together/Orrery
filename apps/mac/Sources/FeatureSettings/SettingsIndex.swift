import Foundation

enum SettingsIndex {
    static let entries: [SettingsEntry] = general + appearance + terminal + agents + notify + connect + shortcuts + about

    static let general: [SettingsEntry] = [
        SettingsEntry("language", .general, "settings.language", detail: "settings.language.detail", words: "language ngon ngu locale tieng viet english"),
        SettingsEntry("loginItem", .general, "set.general.login", detail: "set.general.loginHint", words: "login startup khoi dong cung he dieu hanh"),
        .pref("restore", .general, words: "restore khoi phuc mo lai"),
        SettingsEntry("awake", .general, "set.general.awake", detail: "set.general.awakeHint", words: "awake sleep thuc ngu keep"),
        .pref("tips", .general, advanced: true),
        .pref("bugReportNudge", .general, advanced: true),
    ]

    static let appearance: [SettingsEntry] = [
        SettingsEntry("theme", .appearance, "mist.settings.palette", words: "theme giao dien mau dark light palette bang mau"),
        SettingsEntry("customTheme", .appearance, "mist.custom.title", words: "custom theme tuy chinh mau accent glow tint"),
        SettingsEntry("randomPalette", .appearance, "mist.random.name", words: "random palette ngau nhien keep giu"),
        SettingsEntry("mode", .appearance, "mist.settings.mode", detail: "set2.short.mode", long: "mist.settings.modeHint", words: "mode che do sang toi light dark system he thong"),
        SettingsEntry("zoom", .appearance, "settings.zoom", detail: "settings.zoom.detail", words: "zoom phong to thu nho scale"),
        SettingsEntry("density", .appearance, "themeV96.density.label", detail: "set2.short.density", long: "themeV96.density.hint", words: "density mat do compact comfy"),
        SettingsEntry("uiFont", .appearance, "settings.uiFont", detail: "set2.short.uiFont", long: "settings.uiFont.detail", words: "font giao dien interface chu ui"),
        SettingsEntry("codeFont", .appearance, "settings.codeFont", detail: "set2.short.codeFont", long: "settings.codeFont.detail", words: "font code mono terminal"),
        SettingsEntry("motion", .appearance, "settings.motion", detail: "set2.short.motion", long: "settings.motion.detail", words: "motion chuyen dong animation reduced off full", advanced: true),
        SettingsEntry("clearTerm", .appearance, "mist.settings.clearTerm", detail: "mist.settings.clearTermHint", words: "terminal trong suot clear xoa nen", advanced: true),
        SettingsEntry("stars", .appearance, "mist.settings.stars", detail: "set2.short.stars", long: "themeV95.starsHint", words: "stars sao galaxy", advanced: true),
        SettingsEntry("starsPanels", .appearance, "themeV95.starsPanels", detail: "set2.short.starsPanels", long: "themeV95.starsPanelsHint", words: "stars panels sao trong panel", advanced: true),
        SettingsEntry("footerSys", .appearance, "set.footerSys", detail: "set.footerSysHint", words: "footer cpu ram he thong chan", advanced: true),
        .pref("fileIcons", .appearance, advanced: true, words: "icon explorer atom"),
        .pref("dust", .appearance, advanced: true, words: "bui tan bien hieu ung"),
    ]

    static let terminal: [SettingsEntry] = [
        SettingsEntry("termFont", .terminal, "settings.fontSize", detail: "settings.fontSize.detail", words: "font chu terminal size co chu"),
        .pref("shell", .terminal, words: "shell marks danh dau lenh"),
        .pref("shellDone", .terminal, words: "lenh xong command done"),
        .pref("autoSave", .terminal, words: "auto save tu luu editor"),
        .pref("minimap", .terminal, words: "minimap ban thu nho"),
        .pref("agentShim", .terminal, advanced: true, words: "claude codex resume shim"),
        .pref("freqCommands", .terminal, advanced: true, words: "lenh hay dung frequent"),
        .pref("devPreviewAutoOpen", .terminal, advanced: true, words: "dev server browser preview"),
    ]

    static let agents: [SettingsEntry] = [
        SettingsEntry("statusLine", .agents, "m11.setup.statusLine", words: "status line bridge thiet lap"),
        SettingsEntry("hooks", .agents, "m11.setup.hooks", words: "hooks bridge thiet lap"),
        SettingsEntry("defaultAgent", .agents, "settings.agent", detail: "settings.agent.detail", words: "agent claude codex shell mac dinh default"),
        SettingsEntry("accounts", .agents, "settings.page.accounts", detail: "set2.short.accounts", long: "settings.accounts.note", words: "account tai khoan dang nhap login claude codex"),
        .pref("clickMenu", .agents, words: "menu chon click"),
        .pref("menuToast", .agents, words: "menu toast thong bao"),
        SettingsEntry("queueAutoFill", .agents, "set.workspace.queueAuto", detail: "set.workspace.queueAutoHint", words: "queue hang doi auto fill prompt"),
        .pref("compactAuto", .agents, words: "compact handoff"),
        .pref("secretGuard", .agents, words: "secret bi mat commit push"),
        .pref("dim", .agents, advanced: true, words: "lam mo pane"),
        .pref("foldMerged", .agents, advanced: true, words: "merge rail gom"),
    ]

    static let notify: [SettingsEntry] = [
        SettingsEntry("notifications", .notify, "settings.notify", detail: "set2.short.notifications", long: "settings.notify.detail", words: "notification thong bao he thong macos"),
        .pref("notifyGroup", .notify, words: "gom nhom thong bao group 8s"),
        .pref("toast", .notify, words: "toast thong bao"),
        SettingsEntry("testToast", .notify, "settings.toastTest.action", words: "test thu toast gui"),
        SettingsEntry("clashToast", .notify, "set.notify.clash", detail: "set.notify.clashHint", words: "clash trung file toast"),
        SettingsEntry("events", .notify, "settingsV79.eventsTitle", words: "event su kien waiting done stuck loop context limit"),
        .pref("sound", .notify, words: "am thanh sound chime"),
        .pref("quiet", .notify, words: "gio yen lang quiet hours"),
        .pref("break", .notify, words: "nghi giai lao break nhac"),
        .pref("idle", .notify, words: "idle bo quen ranh"),
        .pref("stuck", .notify, words: "stuck ket treo"),
        .pref("contextWarn", .notify, advanced: true, words: "context token canh bao"),
        .pref("costWarn", .notify, advanced: true, words: "cost chi phi mau"),
        .pref("budget", .notify, advanced: true, words: "budget ngan sach chi phi"),
    ]

    static let connect: [SettingsEntry] = [
        SettingsEntry("telegram", .connect, "set.tele.title", detail: "set2.short.telegram", words: "telegram bot tin nhan"),
        SettingsEntry("phone", .connect, "set.notify.phone", detail: "set2.short.phone", words: "phone dien thoai ntfy discord push"),
        SettingsEntry("remote", .connect, "set.remote.enable", detail: "set.remote.enableHint", words: "remote dien thoai phone ghep pair", gate: .remote),
        SettingsEntry("remoteDevices", .connect, "set.remote.devices", words: "thu hoi revoke phone thiet bi vai tro role", gate: .remote),
        SettingsEntry("remoteLog", .connect, "m4.remote.log.title", words: "log nhat ky truy cap access block chan ip not me", gate: .remote),
        SettingsEntry("remoteTrust", .connect, "m4.remote.trust.title", words: "trust tin cay chan mang network cidr ip block", gate: .remote),
        SettingsEntry("devices", .connect, "set.devices.adb", detail: "set2.short.devices", long: "set.devices.open", words: "adb android thiet bi device emulator", gate: .devices),
        SettingsEntry("deviceAgentInput", .connect, "set.devices.agentInput", detail: "set.devices.agentInputHint", words: "agent cham go nhap thiet bi android tap type input adb", gate: .devices),
        SettingsEntry("github", .connect, "set.int.github", words: "github token tai khoan", advanced: true),
    ]

    static let shortcuts: [SettingsEntry] = [
        SettingsEntry("shortcuts", .shortcuts, "settings.page.shortcuts", detail: "shortcutsV109.hint", words: "shortcut phim tat keyboard doi"),
        .pref("keyHints", .shortcuts, words: "goi y phim hint"),
        SettingsEntry("shortcutSheet", .shortcuts, "settings.help.shortcuts", detail: "settings.help.shortcuts.detail", words: "bang phim tat cheat sheet"),
    ]

    static let about: [SettingsEntry] = [
        SettingsEntry("version", .about, "settings.about", words: "version phien ban build"),
        SettingsEntry("update", .about, "set.about.update", detail: "set2.short.update", long: "upd.autoCheckHint", words: "update cap nhat ban moi"),
        SettingsEntry("whatsNew", .about, "whatsNew.title", words: "whats new co gi moi release"),
        SettingsEntry("backup", .about, "set.data.backup", detail: "set.data.backupHint", words: "backup sao luu xuat export"),
        SettingsEntry("backupRestore", .about, "m11.restore.row", words: "restore import khoi phuc nhap backup"),
        SettingsEntry("fullAccess", .about, "m11.access.full", words: "file access folder quyen thu muc toan quyen"),
        SettingsEntry("forgetGrants", .about, "m11.access.forget", words: "grants forget quen quyen thu muc"),
        SettingsEntry("bugReport", .about, "m11.bug.row", words: "bug report log bao loi"),
        SettingsEntry("capture", .about, "set.int.capture", words: "capture chup anh screenshot thu muc"),
        SettingsEntry("agentData", .about, "set.data.agent", words: "agent data du lieu claude codex"),
        SettingsEntry("disk", .about, "set.data.disk", detail: "set2.short.disk", long: "set.data.diskOpen", words: "disk o dia dung luong"),
        SettingsEntry("licenses", .about, "settings.licenses", words: "license giay phep", advanced: true),
    ]
}
