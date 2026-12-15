use super::registry::SettingsEntry;

type Row = (&'static str, &'static str, &'static str, &'static str, &'static str);

const HEAD: &[Row] = &[
    ("general", "setup", "setup.checklist", "setup.openHint", "desktop"),
    ("general", "language", "settings.language", "", ""),
    ("general", "loginItem", "settings.loginItemMac|settings.loginItem", "settings.loginItemHintMac|settings.loginItemHint", "loginItem"),
    ("general", "restore", "wsRestore.mode", "wsRestore.modeHint", "terminals"),
    ("general", "awake", "awake.setting", "awake.settingHint", "awake"),
    ("general", "tips", "tips.setting", "tips.settingHint", "terminals"),
    ("general", "office", "settings.office", "settings.officeHint", ""),
    ("general", "keyHints", "keys.hints", "keys.hintsHint", ""),
    ("general", "launch", "settings.launchTerminal", "settings.launchTerminalHint", "mac"),
    ("appearance", "theme", "settings.theme", "", ""),
    ("appearance", "stars", "themeV95.stars", "themeV95.starsHint", ""),
    ("appearance", "starsPanels", "themeV95.starsPanels", "themeV95.starsPanelsHint", ""),
    ("appearance", "starsFx", "themeV95.starsFx", "themeV95.starsFxHint", ""),
    ("appearance", "footerSys", "footerSys.setting", "footerSys.settingHint", ""),
    ("appearance", "uiFont", "fonts.ui", "fonts.uiHint", ""),
    ("appearance", "codeFont", "fonts.code", "fonts.codeHint", ""),
    ("appearance", "codesize", "fonts.size", "fonts.sizeHintMac|fonts.sizeHint", ""),
    ("appearance", "appzoom", "fonts.zoom", "fonts.zoomHintMac|fonts.zoomHint", "zoom"),
    ("workspace", "fileIcons", "settings.fileIcons", "settings.fileIconsHint", "terminals"),
    ("workspace", "dust", "settings.dust", "settings.dustHint", "terminals"),
    ("workspace", "secretGuard", "secretGuard.setting", "secretGuard.settingHint", "terminals"),
    ("workspace", "shortcuts", "shortcutsV109.title", "shortcutsV109.hint", "terminals"),
    ("workspace", "savedPrompts", "savedPrompts.title", "savedPrompts.hint", "terminals"),
    ("workspace", "autoSave", "settings.autoSave", "settings.autoSaveHint", "terminals"),
    ("workspace", "minimap", "settings.minimap", "settings.minimapHint", "terminals"),
    ("workspace", "dim", "workspace.dim.setting", "workspace.dim.settingHint", "terminals"),
    ("workspace", "shell", "shellMarks.setting", "shellMarks.settingHint", "terminals"),
    ("workspace", "shellDone", "shellDone.setting", "shellDone.settingHint", "terminals"),
    ("workspace", "compactAuto", "workspace.compact.auto.setting", "workspace.compact.auto.settingHint", "terminals"),
    ("workspace", "clickMenu", "clickMenu.setting", "clickMenu.settingHint", "terminals"),
    ("workspace", "menuToast", "clickMenu.toast", "clickMenu.toastHint", "terminals"),
    ("workspace", "agentShim", "shellMarks.agentShim", "shellMarks.agentShimHint", "terminals"),
    ("notify", "toast", "settings.toast", "settings.toastHintMac|settings.toastHint", "toast"),
    ("notify", "notifyEnable", "settings.notifyEnable", "settings.notifyHint", ""),
    ("notify", "testToast", "settings.toastTest.action", "", "toast"),
];

const TAIL: &[Row] = &[
    ("notify", "clash", "v104.clash.setting", "v104.clash.settingHint", "terminals"),
    ("notify", "sound", "settings.sound", "settings.soundHint", ""),
    ("notify", "quiet", "settings.quiet", "settings.quietHint", "notifyData"),
    ("notify", "idle", "resources.idleSetting", "resources.idleSettingHint", "notifyData"),
    ("notify", "phone", "phone.section", "", "phone"),
    ("telegram", "telegram", "telegram.section", "telegram.enable", "telegram"),
    ("telegram", "tgToken", "tgSetup.search.token", "tgSetup.bot.hint", "telegram"),
    ("telegram", "tgPair", "tgSetup.search.pair", "tgSetup.pair.hint", "telegram"),
    ("telegram", "tgGroup", "tgSetup.search.group", "tgSetup.group.hint", "telegram"),
    ("telegram", "tgTopicsAll", "tgSetup.search.topicsAll", "tgSetup.topics.all", "telegram"),
    ("telegram", "tgReceive", "tgSetup.search.receive", "telegram.receive.switch", "telegram"),
    ("telegram", "tgQuiet", "tgSetup.search.quiet", "tgSetup.quiet.title", "telegram"),
    ("telegram", "tgDigest", "tgSetup.search.digest", "telegram.digest", "telegram"),
    ("telegram", "tgSummary", "tgSetup.search.summary", "telegram.summary", "telegram"),
    ("telegram", "tgBrief", "tgSetup.search.brief", "tgBrief.title", "telegram"),
    ("telegram", "tgTemplates", "tgSetup.search.templates", "tgTemplates.title", "telegram"),
    ("telegram", "tgBigFiles", "tgSetup.search.bigFiles", "telegram.big.title", "telegram"),
    ("telegram", "tgMembers", "tgSetup.search.members", "telegram.members.title", "telegram"),
    ("telegram", "tgStranger", "tgSetup.search.stranger", "telegram.stranger.title", "telegram"),
    ("remote", "remoteConnect", "v113Connect.hero.connect", "v113Connect.hero.none.hint", "remote"),
    ("remote", "remote", "remoteV97.enable", "remoteV97.enableHint", "remote"),
    ("remote", "remoteAdd", "remoteV97.add.title", "remoteV97.add.hint", "remote"),
    ("remote", "remoteInstall", "v106Install.title", "v106Install.hint", "remote"),
    ("remote", "remoteDevices", "remoteV97.devices.title", "", "remote"),
    ("remote", "remoteRelay", "remoteV97.relaySetup.title", "remoteV97.relaySetup.intro", "remote"),
    ("remote", "remotePush", "remoteV97.pushSetup.title", "remoteV97.pushSetup.intro", "remote"),
    ("general", "remoteAwake", "remoteV97.awake", "remoteV97.awakeHint", "remote"),
    ("remote", "remoteLog", "remoteV97.log.title", "", "remote"),
    ("remote", "remoteBlocked", "remoteV98.guard.blockedTitle", "remoteV98.guard.selfHint", "remote"),
    ("remote", "remoteTrusted", "remoteV98.guard.trustedTitle", "remoteV98.guard.trusted.hint", "remote"),
    ("remote", "remoteAccess", "remoteV98.guard.logTitle", "remoteV98.guard.log.hint", "remote"),
    ("devices", "devicesList", "v113Devices.title", "v113Devices.subtitle", ""),
    ("devices", "devicesAdb", "v113Devices.adbRow", "v113Devices.adbRowHint", "devices"),
    ("accounts", "accountsList", "accounts.title", "accounts.intro", ""),
    ("notify", "break", "settings.breakReminder", "settings.breakHint", ""),
    ("notify", "stuck", "settings.stuck", "settings.stuckHint", ""),
    ("notify", "contextWarn", "settings.contextWarn", "settings.contextWarnHint", ""),
    ("about", "bugReportNudge", "bugReport.nudge", "bugReport.nudgeHint", "bugReport"),
    ("notify", "budget", "settings.budget", "settings.budgetHint", ""),
    ("integrations", "github", "github.section", "", "github"),
    ("integrations", "statusLine", "limits.setupTitle", "limits.setupHint", "statusLine"),
    ("integrations", "run", "run.sdk.section", "", "run"),
    ("integrations", "xmlPreview", "xmlPreview.section", "xmlPreview.hint", "xmlPreview"),
    ("integrations", "capture", "capture.section", "capture.folderHint", "capture"),
    ("integrations", "dsStatus", "deepseekSetup.status", "deepseekSetup.intro", "deepseek"),
    ("integrations", "dsUpdate", "deepseekSetup.update.check", "", "deepseek"),
    ("integrations", "dsKey", "deepseekSetup.apiKey", "deepseekSetup.apiKeyHint", "deepseek"),
    ("integrations", "dsLogout", "deepseekSetup.logout", "deepseekSetup.logoutHint", "deepseek"),
    ("integrations", "dsTelemetry", "deepseekSetup.telemetry", "deepseekSetup.telemetryHint", "deepseek"),
    ("integrations", "dsSync", "deepseekSetup.sync", "deepseekSetup.syncHint", "deepseek"),
    ("data", "sensitive", "sensitive.section", "sensitive.hint", ""),
    ("data", "fullAccess", "settings.fullAccess", "settings.fullAccessHint", "grants"),
    ("data", "forgetGrants", "settings.forgetGrants", "settings.forgetGrantsHint", "grants"),
    ("data", "agentData", "agentData.section", "", "agentData"),
    ("data", "backup", "backup.section", "backup.autoHint", "backup"),
    ("data", "diskMap", "diskMap.settings.title", "diskMap.settings.hint", ""),
    ("data", "disk", "disk.setting", "disk.settingHint", "disk"),
    ("about", "update", "update.section", "", "updater"),
    ("about", "help-whatsNew", "whatsNew.open", "", ""),
    ("about", "help-tour", "tour.open", "settings.tourHint", ""),
    ("about", "help-wsTour", "wsHelp.tour", "", "terminals"),
    ("about", "bugReport", "bugReport.section", "bugReport.hint", "bugReport"),
    ("about", "help-diag", "diag.open", "settings.diagHint", ""),
    ("about", "help-fonts", "fonts.licenses", "fonts.licensesHint", ""),
    ("about", "help-fileIcons", "settings.fileIconsLicense", "settings.fileIconsLicenseHint", "terminals"),
    ("about", "help-habblaud", "settings.habblaudLicense", "settings.habblaudLicenseHint", ""),
];

const NEXT_EXTRA: &[Row] = &[
    ("appearance", "mode", "mist.settings.mode", "mist.settings.modeHint", ""),
    ("appearance", "clearTerm", "mist.settings.clearTerm", "mist.settings.clearTermHint", ""),
    ("appearance", "motion", "mist.settings.motion", "mist.settings.motionHint", ""),
    ("appearance", "stars", "mist.settings.stars", "mist.settings.starsOnly", ""),
    ("appearance", "density", "themeV96.density.label", "themeV96.density.hint", ""),
];

fn opt(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

fn build(rows: &[Row], pick: &dyn Fn(&'static str) -> &'static str) -> Vec<SettingsEntry> {
    rows.iter()
        .map(|(page, id, label, hint, needs)| SettingsEntry { page: page.to_string(), id: id.to_string(), label_key: pick(label).to_string(), hint_key: opt(pick(hint)), needs: opt(needs) })
        .collect()
}

fn split(s: &'static str, mac: bool) -> &'static str {
    match s.split_once('|') {
        Some((m, w)) => if mac { m } else { w },
        None => s,
    }
}

pub fn head(mac: bool) -> Vec<SettingsEntry> {
    build(HEAD, &|s| split(s, mac))
}

pub fn tail() -> Vec<SettingsEntry> {
    build(TAIL, &|s| s)
}

pub fn next_extra() -> Vec<SettingsEntry> {
    build(NEXT_EXTRA, &|s| s)
}
