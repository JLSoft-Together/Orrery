import Foundation
@preconcurrency import OrreryFFI

public enum NotifyLevel: String, Sendable, CaseIterable, Equatable {
    case all, waiting, off
}

public enum NotifyLevelCore {
    public static func canonical(_ path: String) -> String {
        var out = URL(fileURLWithPath: path).resolvingSymlinksInPath().path
        while out.count > 1, out.hasSuffix("/") { out.removeLast() }
        return out
    }

    public static func level(raw: String?, cwd: String?) -> NotifyLevel {
        NotifyLevel(rawValue: OrreryFFI.notifyLevelFor(raw: raw, cwd: cwd)) ?? .all
    }

    public static func setting(raw: String?, root: String, level: NotifyLevel) -> String {
        OrreryFFI.notifyLevelSet(raw: raw, root: root, level: level.rawValue)
    }

    public static func allows(raw: String?, cwd: String?, kind: String) -> Bool {
        OrreryFFI.notifyLevelAllows(raw: raw, cwd: cwd, kind: kind)
    }
}
