import Foundation
import OrreryBridge

public struct LaunchResumeItem: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var cwd: String
    public var started: Date?
    public var command: String

    public init(id: String, title: String, cwd: String, started: Date?, command: String) {
        self.id = id
        self.title = title
        self.cwd = cwd
        self.started = started
        self.command = command
    }
}

public struct LaunchResumeList: Sendable, Equatable {
    public var items: [LaunchResumeItem]
    public var loaded: Bool

    public init(items: [LaunchResumeItem], loaded: Bool) {
        self.items = items
        self.loaded = loaded
    }

    public static let none = LaunchResumeList(items: [], loaded: true)
}

public struct LaunchResumeView: Sendable, Equatable {
    public var rows: [LaunchResumeItem]
    public var more: Int
    public var loaded: Bool

    public var isHidden: Bool { loaded && rows.isEmpty }
}

public enum LaunchResume {
    public static let pageSize = 8
    public static let maxShown = 40
    public static let loadTimeout: Double = 5

    public static func belongs(_ cwd: String, to project: String) -> Bool {
        let a = trimmed(cwd)
        let p = trimmed(project)
        return a == p || a.hasPrefix(p + "/")
    }

    public static func view(_ list: LaunchResumeList, expanded: Bool) -> LaunchResumeView {
        let all = Array(list.items.prefix(maxShown))
        let rows = expanded ? all : Array(all.prefix(pageSize))
        return LaunchResumeView(rows: rows, more: all.count - rows.count, loaded: list.loaded)
    }

    private static func trimmed(_ s: String) -> String {
        s.count > 1 && s.hasSuffix("/") ? String(s.dropLast()) : s
    }
}

public struct LaunchHooks {
    public var resume: (String) -> LaunchResumeList
    public var isRepo: (String) -> Bool
    public var stamp: () -> Int
    public var retry: () -> Void
    public var accounts: @MainActor () async -> LaunchAccounts?
    public var pickAccount: @MainActor (String, String) async -> Bool

    public init(
        resume: @escaping (String) -> LaunchResumeList = { _ in .none }, isRepo: @escaping (String) -> Bool = { _ in false },
        stamp: @escaping () -> Int = { 0 }, retry: @escaping () -> Void = {},
        accounts: @escaping @MainActor () async -> LaunchAccounts? = { nil },
        pickAccount: @escaping @MainActor (String, String) async -> Bool = { _, _ in false }
    ) {
        self.accounts = accounts
        self.pickAccount = pickAccount
        self.resume = resume
        self.isRepo = isRepo
        self.stamp = stamp
        self.retry = retry
    }
}
