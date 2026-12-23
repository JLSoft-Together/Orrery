import Foundation
@preconcurrency import OrreryFFI

public enum InstanceAction: Equatable, Sendable {
    case keep
    case exitSilently
    case alertAndExit(String)
}

public enum InstanceEventAction: Equatable, Sendable {
    case show
    case quit
}

public struct AskQuitCopy: Equatable, Sendable {
    public let title: String
    public let message: String
    public let confirm: String
    public let cancel: String
}

public enum InstancePolicy {
    public static func askQuit(channel: String, version: String, s: (String) -> String, f: (String, String, String) -> String) -> AskQuitCopy {
        AskQuitCopy(title: s("instance.askQuit.title"), message: f("instance.askQuit.message", channel, version), confirm: s("instance.askQuit.confirm"), cancel: s("action.cancel"))
    }

    public static func action(for kind: InstanceKindDto) -> InstanceAction {
        switch kind {
        case .owner: .keep
        case .done: .exitSilently
        case .declined: .alertAndExit("instance.declined")
        case .notResponding: .alertAndExit("instance.notResponding")
        case .legacyRunning: .alertAndExit("instance.legacyRunning")
        case .inUse: .alertAndExit("instance.inUse")
        }
    }

    public static func eventAction(for event: CtlEventDto) -> InstanceEventAction {
        switch event {
        case .show, .link: .show
        case .quit: .quit
        }
    }

    struct RunningApp: Equatable, Sendable {
        var pid: Int32
        var bundle: String?
        var native: Bool
    }

    static func legacyRunning(_ apps: [RunningApp], own: Int32) -> Bool {
        apps.contains { $0.bundle == legacyBundle && $0.pid != own && !$0.native }
    }

    static func isNative(info: [String: Any]?) -> Bool {
        info?["OrreryFullVersion"] != nil
    }

    public static func shouldAcquire(env: [String: String], core: Bool) -> Bool {
        core && (env["ORRERY_SNAPSHOT_DIR"] ?? "").isEmpty && !e2eNoSingle(env)
    }

    static func e2eNoSingle(_ env: [String: String]) -> Bool {
        #if ORRERY_E2E
        env["ORRERY_E2E_NO_SINGLE"] == "1" && (env["ORRERY_E2E_TOKEN"] ?? "").count >= 16
        #else
        false
        #endif
    }

    public static func dataDir(env: [String: String], defaults: [String: String]) -> String? {
        let asked = env["CCM_DATA_DIR"] ?? ""
        if !asked.isEmpty { return asked }
        return defaults["CCM_DATA_DIR"]
    }

    public static let legacyBundle = "dev.ccm.monitor"
    public static let channels: Set<String> = ["preview", "stable"]

    public static func channelName(info: [String: Any]?) -> String {
        guard let value = info?["OrreryChannel"] as? String, channels.contains(value) else { return "preview" }
        return value
    }

    public static func fullVersion(info: [String: Any]?) -> String {
        if let full = info?["OrreryFullVersion"] as? String, !full.isEmpty, !full.hasPrefix("$(") { return full }
        return info?["CFBundleShortVersionString"] as? String ?? "0.0.0"
    }

    public static var channel: String { channelName(info: Bundle.main.infoDictionary) }
    public static var version: String { fullVersion(info: Bundle.main.infoDictionary) }
}
