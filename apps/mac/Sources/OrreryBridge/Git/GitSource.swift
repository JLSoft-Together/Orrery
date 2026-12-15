import Foundation

public enum GitChangeKind: String, Sendable, Equatable, CaseIterable {
    case modified, added, deleted, renamed, untracked, conflicted, typeChanged

    public var letter: String {
        switch self {
        case .modified: "M"
        case .added: "A"
        case .deleted: "D"
        case .renamed: "R"
        case .untracked: "U"
        case .conflicted: "!"
        case .typeChanged: "T"
        }
    }
}

public struct GitFileChange: Sendable, Equatable, Identifiable {
    public var path: String
    public var oldPath: String?
    public var kind: GitChangeKind
    public var staged: Bool
    public var id: String { path }

    public init(path: String, oldPath: String? = nil, kind: GitChangeKind, staged: Bool = false) {
        self.path = path
        self.oldPath = oldPath
        self.kind = kind
        self.staged = staged
    }
}

public struct GitWorktree: Sendable, Equatable {
    public var path: String
    public var branch: String?
    public var bare: Bool
    public var detached: Bool

    public init(path: String, branch: String? = nil, bare: Bool = false, detached: Bool = false) {
        self.path = path
        self.branch = branch
        self.bare = bare
        self.detached = detached
    }
}

public enum GitError: Error, Sendable, Equatable {
    case unavailable
    case notRepository
    case timedOut
    case failed(Int32)
}

public protocol GitSource: Sendable {
    func status(repo: String) async throws -> [GitFileChange]
    func diff(repo: String, change: GitFileChange) async throws -> String
    func worktrees(repo: String) async throws -> [GitWorktree]
}

public struct UnavailableGitSource: GitSource {
    public init() {}
    public func status(repo: String) async throws -> [GitFileChange] { throw GitError.unavailable }
    public func diff(repo: String, change: GitFileChange) async throws -> String { throw GitError.unavailable }
    public func worktrees(repo: String) async throws -> [GitWorktree] { throw GitError.unavailable }
}

public enum GitSourceFactory {
    public static func make(environment: [String: String] = ProcessInfo.processInfo.environment) -> any GitSource {
        environment["ORRERY_SOURCE"] == "fixture" ? SampleGitSource() : ProcessGitSource()
    }
}
