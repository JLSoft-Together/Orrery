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

public enum InstancePolicy {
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

    public static func legacyRunning(_ bundles: [String?]) -> Bool {
        bundles.contains(legacyBundle)
    }

    public static func shouldAcquire(env: [String: String], core: Bool) -> Bool {
        core && (env["ORRERY_SNAPSHOT_DIR"] ?? "").isEmpty
    }

    public static func dataDir(env: [String: String], defaults: [String: String]) -> String? {
        let asked = env["CCM_DATA_DIR"] ?? ""
        if !asked.isEmpty { return asked }
        return defaults["CCM_DATA_DIR"]
    }

    public static let legacyBundle = "dev.ccm.monitor"
    public static let channel = "preview"
}
