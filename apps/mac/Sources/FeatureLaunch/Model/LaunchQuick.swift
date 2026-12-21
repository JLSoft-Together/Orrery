import Foundation

public enum LaunchQuickKind: String, Sendable, CaseIterable {
    case devUrl, browser, files, changes, log, browse, home

    public var titleKey: String { "launch.q.\(rawValue)" }
}

public enum LaunchQuickAction: Sendable, Equatable {
    case files(root: String?)
    case changes(repo: String)
    case log(repo: String)
    case browse
    case home
    case open(URL)
}

public struct LaunchQuickRow: Sendable, Equatable, Identifiable {
    public var kind: LaunchQuickKind
    public var reason: String?

    public var id: String { kind.rawValue }
    public var enabled: Bool { reason == nil }
}

public struct LaunchQuickContext: Sendable, Equatable {
    public var local: Bool
    public var hasProject: Bool
    public var isRepo: Bool
    public var hasDevUrl: Bool

    public init(local: Bool, hasProject: Bool, isRepo: Bool, hasDevUrl: Bool = false) {
        self.local = local
        self.hasProject = hasProject
        self.isRepo = isRepo
        self.hasDevUrl = hasDevUrl
    }
}

public enum LaunchQuick {
    public static func rows(_ ctx: LaunchQuickContext) -> [LaunchQuickRow] {
        let remote = ctx.local ? nil : "launch.q.remote"
        var out = [
            LaunchQuickRow(kind: .devUrl, reason: ctx.hasDevUrl ? nil : "launch.q.devUrlNone"),
            LaunchQuickRow(kind: .browser, reason: nil),
            LaunchQuickRow(kind: .files, reason: remote),
        ]
        if ctx.local, ctx.isRepo, ctx.hasProject {
            out.append(LaunchQuickRow(kind: .changes, reason: nil))
            out.append(LaunchQuickRow(kind: .log, reason: nil))
        }
        out.append(LaunchQuickRow(kind: .browse, reason: remote))
        out.append(LaunchQuickRow(kind: .home, reason: remote))
        return out
    }

    public static func action(_ kind: LaunchQuickKind, project: String?) -> LaunchQuickAction? {
        switch kind {
        case .files: .files(root: project)
        case .changes: project.map { .changes(repo: $0) }
        case .log: project.map { .log(repo: $0) }
        case .browse: .browse
        case .home: .home
        case .devUrl, .browser: nil
        }
    }
}
