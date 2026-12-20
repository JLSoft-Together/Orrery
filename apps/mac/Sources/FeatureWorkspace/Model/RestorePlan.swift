import Foundation

public enum RestoreMode: String, CaseIterable, Sendable {
    case ask, auto, off

    public static let prefKey = "ccm.workspace.restoreMode"

    public static func read(_ stored: String?) -> RestoreMode {
        stored.flatMap(RestoreMode.init(rawValue:)) ?? .ask
    }
}

public struct RestoreRun: Sendable, Equatable {
    public var first: Bool
    public var unclean: Bool

    public init(first: Bool, unclean: Bool) {
        self.first = first
        self.unclean = unclean
    }
}

public enum RestoreDecision: Sendable, Equatable {
    case nothing
    case auto
    case picker(unclean: Bool)

    public static func decide(run: RestoreRun, mode: RestoreMode, hasLast: Bool, noPanes: Bool) -> RestoreDecision {
        guard run.first, hasLast, noPanes else { return .nothing }
        switch mode {
        case .off: return .nothing
        case .auto: return .auto
        case .ask: return .picker(unclean: run.unclean)
        }
    }
}

public struct RestoreProject: Sendable, Equatable, Identifiable {
    public var key: String
    public var cwd: String?
    public var tabs: Int

    public var id: String { key }

    public var name: String {
        guard let cwd, !cwd.isEmpty else { return key }
        return cwd.split(separator: "/").last.map(String.init) ?? cwd
    }
}

public enum RestoreChoice: Sendable, Equatable {
    case run(Set<String>)
    case layoutOnly
}

extension SavedTab {
    var projectKey: String { cwd ?? "" }
    var runs: Bool { kind == .session || kind == .shell }
}

extension SavedLayout {
    public var restoreProjects: [RestoreProject] {
        var out: [RestoreProject] = []
        for tab in groups.flatMap(\.tabs) {
            let key = tab.projectKey
            let at = out.firstIndex { $0.key == key } ?? {
                out.append(RestoreProject(key: key, cwd: tab.cwd, tabs: 0))
                return out.count - 1
            }()
            if tab.runs { out[at].tabs += 1 }
        }
        return out.filter { $0.tabs > 0 }
    }

    public func filtered(_ choice: RestoreChoice, gone: Set<String> = []) -> SavedLayout {
        var out = self
        out.groups = groups.map { g in
            var group = g
            let active = g.tabs.indices.contains(g.activeIndex) ? g.tabs[g.activeIndex] : nil
            group.tabs = g.tabs.filter { tab in
                guard tab.runs else { return true }
                if gone.contains(tab.projectKey) && tab.kind == .shell { return false }
                switch choice {
                case .layoutOnly: return tab.kind != .shell
                case .run(let keys): return keys.contains(tab.projectKey)
                }
            }
            group.activeIndex = active.flatMap { a in group.tabs.firstIndex(of: a) } ?? 0
            return group
        }
        return out
    }
}

public struct RestorePicker: Sendable, Equatable {
    public let projects: [RestoreProject]
    public let gone: Set<String>
    public private(set) var picked: Set<String>

    public init(projects: [RestoreProject], gone: Set<String> = []) {
        self.projects = projects
        self.gone = gone
        picked = Set(projects.map(\.key)).subtracting(gone)
    }

    public var pickable: Bool { projects.count > 1 }

    public func isGone(_ key: String) -> Bool { gone.contains(key) }

    public func isPicked(_ key: String) -> Bool { picked.contains(key) && !gone.contains(key) }

    private var live: Set<String> { Set(projects.map(\.key)).subtracting(gone) }

    public var allPicked: Bool { !live.isEmpty && live.isSubset(of: picked) }

    public mutating func toggle(_ key: String) {
        guard pickable, !gone.contains(key), projects.contains(where: { $0.key == key }) else { return }
        if picked.contains(key) { picked.remove(key) } else { picked.insert(key) }
    }

    public mutating func toggleAll() {
        guard pickable else { return }
        picked = allPicked ? [] : live
    }

    public var runCount: Int {
        projects.filter { isPicked($0.key) }.reduce(0) { $0 + $1.tabs }
    }

    public var choice: RestoreChoice {
        let keys = picked.intersection(live)
        return keys.isEmpty ? .layoutOnly : .run(keys)
    }
}
