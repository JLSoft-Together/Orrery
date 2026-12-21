import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class NotifyLevelStore {
    @ObservationIgnored private let defaults: UserDefaults
    private var raw: String?

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        raw = defaults.string(forKey: Prefs.notifyProjects)
    }

    public func level(for cwd: String?) -> NotifyLevel {
        NotifyLevelCore.level(raw: raw, cwd: cwd)
    }

    public func allows(_ cwd: String?, kind: String) -> Bool {
        NotifyLevelCore.allows(raw: raw, cwd: cwd, kind: kind)
    }

    public func set(_ level: NotifyLevel, root: String) {
        let next = NotifyLevelCore.setting(raw: raw, root: root, level: level)
        raw = next
        defaults.set(next, forKey: Prefs.notifyProjects)
    }
}
