import Foundation
import Observation

public struct ProjectEntry: Equatable, Identifiable, Sendable {
    public var key: String
    public var name: String
    public var root: String
    public var branch: String?
    public var starred: Bool
    public var open: Bool
    public var tabCount: Int
    public var needs: Int
    public var errors: Int
    public var lastUsed: Date?

    public var id: String { key }

    public init(
        key: String, name: String, root: String, branch: String? = nil, starred: Bool = false, open: Bool = false,
        tabCount: Int = 0, needs: Int = 0, errors: Int = 0, lastUsed: Date? = nil
    ) {
        self.key = key
        self.name = name
        self.root = root
        self.branch = branch
        self.starred = starred
        self.open = open
        self.tabCount = tabCount
        self.needs = needs
        self.errors = errors
        self.lastUsed = lastUsed
    }
}

public enum ProjectSwitch {
    public static func rank(_ entries: [ProjectEntry], mru: [String], query: String) -> [ProjectEntry] {
        let pos = Dictionary(mru.enumerated().map { ($1, $0) }, uniquingKeysWith: { a, _ in a })
        let filtered = entries.filter { TextFold.matches(query, in: [$0.name, $0.root, $0.branch]) }
        return filtered.sorted { a, b in
            if a.open != b.open { return a.open }
            if a.open {
                let pa = pos[a.key] ?? Int.max
                let pb = pos[b.key] ?? Int.max
                if pa != pb { return pa < pb }
                if let la = a.lastUsed, let lb = b.lastUsed, la != lb { return la > lb }
            } else if a.starred != b.starred {
                return a.starred
            }
            let c = a.name.localizedCaseInsensitiveCompare(b.name)
            return c == .orderedSame ? a.key < b.key : c == .orderedAscending
        }
    }
}

@MainActor
@Observable
public final class ProjectMRU {
    public static let key = "ccm.mac.projectMru.v1"
    public static let maxEntries = 60

    public private(set) var keys: [String]
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        keys = defaults.stringArray(forKey: Self.key) ?? []
    }

    public func touch(_ key: String) {
        guard !key.isEmpty else { return }
        keys.removeAll { $0 == key }
        keys.insert(key, at: 0)
        if keys.count > Self.maxEntries { keys.removeLast(keys.count - Self.maxEntries) }
        defaults.set(keys, forKey: Self.key)
    }
}

@MainActor
@Observable
public final class ProjectForget {
    public static let key = "ccm.mac.projectForget.v1"
    public static let maxEntries = 200

    public private(set) var stamps: [String: Double]
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        stamps = (defaults.dictionary(forKey: Self.key) as? [String: Double]) ?? [:]
    }

    public func forget(_ key: String, now: Date = Date()) {
        guard !key.isEmpty else { return }
        stamps[key] = now.timeIntervalSince1970
        if stamps.count > Self.maxEntries {
            for (k, _) in stamps.sorted(by: { $0.value < $1.value }).prefix(stamps.count - Self.maxEntries) { stamps[k] = nil }
        }
        defaults.set(stamps, forKey: Self.key)
    }

    public func isHidden(_ key: String, lastActivity: Date?) -> Bool {
        guard let at = stamps[key] else { return false }
        guard let lastActivity, lastActivity.timeIntervalSince1970 > at else { return true }
        return false
    }

    public func heal(_ key: String, lastActivity: Date?) {
        guard let at = stamps[key], let lastActivity, lastActivity.timeIntervalSince1970 > at else { return }
        stamps[key] = nil
        defaults.set(stamps, forKey: Self.key)
    }

    public func restore(_ key: String) {
        guard stamps[key] != nil else { return }
        stamps[key] = nil
        defaults.set(stamps, forKey: Self.key)
    }
}
