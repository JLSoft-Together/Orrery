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
