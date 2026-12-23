import Foundation

public enum PrefKind: Sendable, Equatable {
    case flag(Bool)
    case choice([String], String)
    case count([Int], Int)
    case time(String)
}

public struct PrefDef: Sendable, Equatable {
    public let id: String
    public let key: String
    public let kind: PrefKind
    public let label: String
    public let hint: String?

    init(_ id: String, _ key: String, _ kind: PrefKind, _ label: String = "", _ hint: String? = nil) {
        self.id = id
        self.key = key
        self.kind = kind
        self.label = label
        self.hint = hint
    }

    public var fieldID: String { "settings.field.\(key)" }
}

public enum PrefDefs {
    public static let restoreModes = ["ask", "auto", "off"]
    public static let autoSaveModes = ["off", "afterDelay", "onFocusChange", "onWindowChange"]
    public static let autoSaveDelays = [500, 1000, 2000, 5000]
    public static let shellDoneSeconds = [5, 10, 30, 60, 300]
    public static let fileIconStyles = ["atom", "simple"]
    public static let paneLimits = [4, 6, 8, 10, 12, 16]
    public static let idleMinutes = [0, 15, 30, 60, 120, 240]
    public static let stuckMinutes = [0, 5, 10, 15, 30]
    public static let contextWarn = [0, 100_000, 200_000, 500_000, 1_000_000, 2_000_000]
    public static let costWarn = [0, 1, 5, 10, 25, 50]
    public static let budget = [0, 5, 10, 25, 50, 100]
    public static let breakMinutes = 45
    public static let timeStepMinutes = 30

    public static let notifyKinds: [(kind: String, toast: String, app: String?)] = [
        ("waiting", "toastWaiting", "notifyWaiting"),
        ("done", "toastDone", "notifyDone"),
        ("stuck", "toastStuck", "notifyStuck"),
        ("loop", "toastLoop", "notifyLoop"),
        ("context", "toastContext", "notifyContext"),
        ("limit", "toastLimit", "notifyLimit"),
        ("job", "toastJob", nil),
        ("idle", "toastIdle", nil),
        ("sensitive", "toastSensitive", nil),
        ("disk", "toastDisk", nil),
    ]

    public static let all: [PrefDef] = [
        PrefDef("keyHints", "ccm.keyHints", .flag(true), "keys.hints", "keys.hintsHint"),
        PrefDef("tips", "ccm.tips", .flag(true), "tips.setting", "tips.settingHint"),
        PrefDef("restore", "ccm.workspace.restoreMode", .choice(restoreModes, "ask"), "wsRestore.mode", "wsRestore.modeHint"),
        PrefDef("autoSave", "ccm.autoSave", .choice(autoSaveModes, "off"), "settings.autoSave", "settings.autoSaveHint"),
        PrefDef("autoSaveDelay", "ccm.autoSaveDelay", .count(autoSaveDelays, 1000), "settings.autoSaveDelay"),
        PrefDef("minimap", "ccm.minimap", .flag(true), "settings.minimap", "settings.minimapHint"),
        PrefDef("maxPanes", "ccm.workspace.maxPanes", .count(paneLimits, 12), "set.workspace.maxPanes", "set.workspace.maxPanesHint"),
        PrefDef("dim", "ccm.workspace.dim", .flag(false), "workspace.dim.setting", "workspace.dim.settingHint"),
        PrefDef("shell", "ccm.shellIntegration", .flag(true), "shellMarks.setting", "shellMarks.settingHint"),
        PrefDef("shellDone", "ccm.shellDone", .flag(true), "shellDone.setting", "c3.set.shellDoneHint"),
        PrefDef("shellDoneSeconds", "ccm.shellDoneSeconds", .count(shellDoneSeconds, 10), "shellDone.seconds"),
        PrefDef("compactAuto", "ccm.compactAuto", .flag(true), "workspace.compact.auto.setting", "workspace.compact.auto.settingHint"),
        PrefDef("clickMenu", "ccm.clickMenu", .flag(true), "clickMenu.setting", "clickMenu.settingHint"),
        PrefDef("menuToast", "ccm.menuToast", .flag(true), "clickMenu.toast", "clickMenu.toastHint"),
        PrefDef("agentShim", "ccm.agentShim", .flag(true), "shellMarks.agentShim", "c3.set.agentShimHint"),
        PrefDef("fileIcons", "ccm.fileIcons", .choice(fileIconStyles, "atom"), "settings.fileIcons", "settings.fileIconsHint"),
        PrefDef("dust", "ccm.dust", .flag(false), "settings.dust", "settings.dustHint"),
        PrefDef("foldMerged", "ccm.rail.foldMerged", .flag(true), "railV92.foldSetting", "railV92.foldSettingHint"),
        PrefDef("devPreviewAutoOpen", "ccm.devPreview.autoOpen", .flag(true), "workspace.devServer.autoOpen", "workspace.devServer.autoOpenHint"),
        PrefDef("freqCommands", "ccm.freqCmds.show", .flag(true), "freqCmd.setting", "freqCmd.settingHint"),
        PrefDef("secretGuard", "ccm.secretGuard", .flag(true), "secretGuard.setting", "secretGuard.settingHint"),
        PrefDef("clash", "ccm.notify.clash", .flag(true), "v104.clash.setting", "v104.clash.settingHint"),
        PrefDef("notifyEnable", "ccm.notify", .flag(true), "settings.notifyEnable", "settings.notifyHint"),
        PrefDef("notifyGroup", "ccm.notify.group", .flag(true), "set.notify.group", "set.notify.groupHint"),
        PrefDef("toast", "ccm.toast", .flag(true), "settings.toast", "settings.toastHint"),
        PrefDef("notifyWaiting", "ccm.notify.waiting", .flag(true)),
        PrefDef("notifyDone", "ccm.notify.done", .flag(true)),
        PrefDef("notifyStuck", "ccm.notify.stuck", .flag(true)),
        PrefDef("notifyLoop", "ccm.notify.loop", .flag(true)),
        PrefDef("notifyContext", "ccm.notify.context", .flag(true)),
        PrefDef("notifyLimit", "ccm.notify.limit", .flag(true)),
        PrefDef("toastWaiting", "ccm.toast.kind.waiting", .flag(true)),
        PrefDef("toastDone", "ccm.toast.kind.done", .flag(true)),
        PrefDef("toastStuck", "ccm.toast.kind.stuck", .flag(true)),
        PrefDef("toastLoop", "ccm.toast.kind.loop", .flag(true)),
        PrefDef("toastContext", "ccm.toast.kind.context", .flag(true)),
        PrefDef("toastLimit", "ccm.toast.kind.limit", .flag(true)),
        PrefDef("toastJob", "ccm.toast.kind.job", .flag(true)),
        PrefDef("toastIdle", "ccm.toast.kind.idle", .flag(true)),
        PrefDef("toastSensitive", "ccm.toast.kind.sensitive", .flag(true)),
        PrefDef("toastDisk", "ccm.toast.kind.disk", .flag(true)),
        PrefDef("sound", "ccm.sound", .flag(false), "settings.sound", "settings.soundHint"),
        PrefDef("quiet", "ccm.quiet.enabled", .flag(false), "settings.quiet", "settings.quietHint"),
        PrefDef("quietFrom", "ccm.quiet.from", .time("22:00"), "settings.quietFrom"),
        PrefDef("quietTo", "ccm.quiet.to", .time("07:00"), "settings.quietTo"),
        PrefDef("idle", "ccm.idleMinutes", .count(idleMinutes, 60), "resources.idleSetting", "resources.idleSettingHint"),
        PrefDef("break", "ccm.breakReminder", .flag(true), "settings.breakReminder", "settings.breakHint"),
        PrefDef("stuck", "ccm.stuckMin", .count(stuckMinutes, 10), "settings.stuck", "settings.stuckHint"),
        PrefDef("contextWarn", "ccm.contextWarn", .count(contextWarn, 500_000), "settings.contextWarn", "c3.set.contextWarnHint"),
        PrefDef("costWarn", "ccm.costWarn", .count(costWarn, 5), "sessionChipV121.settingCostWarn", "sessionChipV121.settingCostWarnHint"),
        PrefDef("budget", "ccm.budget", .count(budget, 0), "settings.budget", "c3.set.budgetHint"),
        PrefDef("bugReportNudge", "ccm.bugReport.nudge", .flag(true), "bugReport.nudge", "bugReport.nudgeHint"),
    ]

    public static func def(_ id: String) -> PrefDef? { all.first { $0.id == id } }

    public static func isHM(_ v: String) -> Bool {
        let parts = v.split(separator: ":", omittingEmptySubsequences: false)
        guard v.count == 5, parts.count == 2, parts[0].count == 2, parts[1].count == 2,
              let h = Int(parts[0]), let m = Int(parts[1]) else { return false }
        return h < 24 && m < 60
    }

    public static func shiftTime(_ v: String, by delta: Int) -> String {
        let parts = v.split(separator: ":").compactMap { Int($0) }
        let base = parts.count == 2 ? parts[0] * 60 + parts[1] : 0
        let day = 24 * 60
        let t = ((base + delta) % day + day) % day
        return String(format: "%02d:%02d", t / 60, t % 60)
    }

    public static func valid(_ kind: PrefKind, _ raw: String) -> Bool {
        switch kind {
        case .flag: raw == "0" || raw == "1"
        case .choice(let list, _): list.contains(raw)
        case .count(let list, _): Int(raw).map(list.contains) ?? false
        case .time: isHM(raw)
        }
    }
}
