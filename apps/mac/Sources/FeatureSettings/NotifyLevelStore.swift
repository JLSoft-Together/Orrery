import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class NotifyLevelStore {
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private var port: NotifyLevelPort?
    @ObservationIgnored private var dirty = false
    @ObservationIgnored private var saveChain: Task<Void, Never>?
    private var raw: String?

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        raw = defaults.bool(forKey: Prefs.notifyProjectsMigrated) ? nil : defaults.string(forKey: Prefs.notifyProjects)
    }

    public func level(for cwd: String?) -> NotifyLevel {
        NotifyLevelCore.level(raw: raw, cwd: cwd.map(NotifyLevelCore.canonical))
    }

    public func allows(_ cwd: String?, kind: String) -> Bool {
        NotifyLevelCore.allows(raw: raw, cwd: cwd.map(NotifyLevelCore.canonical), kind: kind)
    }

    public func set(_ level: NotifyLevel, root: String) {
        set(level, roots: [root])
    }

    public func set(_ level: NotifyLevel, roots: [String]) {
        var next = raw
        for root in roots { next = NotifyLevelCore.setting(raw: next, root: NotifyLevelCore.canonical(root), level: level) }
        guard let next else { return }
        raw = next
        guard let port else {
            dirty = true
            if !defaults.bool(forKey: Prefs.notifyProjectsMigrated) { defaults.set(next, forKey: Prefs.notifyProjects) }
            return
        }
        let prev = saveChain
        saveChain = Task {
            await prev?.value
            _ = await port.save(next)
        }
    }

    public func flush() async {
        await saveChain?.value
    }

    public func attach(_ port: NotifyLevelPort) async {
        guard let stored = await port.load() else { return }
        let core = stored.isEmpty ? nil : stored
        let legacy = defaults.bool(forKey: Prefs.notifyProjectsMigrated) ? nil : defaults.string(forKey: Prefs.notifyProjects)
        let pick = dirty ? raw : (core ?? legacy)
        if let pick, pick != core {
            guard await port.save(pick) else {
                raw = pick
                return
            }
        }
        raw = pick
        dirty = false
        self.port = port
        defaults.removeObject(forKey: Prefs.notifyProjects)
        defaults.set(true, forKey: Prefs.notifyProjectsMigrated)
    }
}
