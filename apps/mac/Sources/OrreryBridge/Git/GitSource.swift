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

public struct GitNumstat: Sendable, Equatable {
    public var added: Int
    public var removed: Int

    public init(added: Int, removed: Int) {
        self.added = added
        self.removed = removed
    }
}

public enum GitStageState: String, Sendable, Equatable {
    case unstaged, partial, staged
}

public struct GitFileChange: Sendable, Equatable, Identifiable {
    public var path: String
    public var oldPath: String?
    public var kind: GitChangeKind
    public var staged: Bool
    public var unstaged: Bool
    public var id: String { path }

    public init(path: String, oldPath: String? = nil, kind: GitChangeKind, staged: Bool = false, unstaged: Bool? = nil) {
        self.path = path
        self.oldPath = oldPath
        self.kind = kind
        self.staged = staged
        self.unstaged = unstaged ?? !staged
    }

    public var stageState: GitStageState {
        if staged && unstaged { return .partial }
        return staged ? .staged : .unstaged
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

public struct GitBranch: Sendable, Equatable, Identifiable {
    public var name: String
    public var current: Bool
    public var id: String { name }

    public init(name: String, current: Bool = false) {
        self.name = name
        self.current = current
    }
}

public enum GitDiffSide: String, Sendable, Equatable, CaseIterable {
    case unstaged, staged
}

public enum GitPatchAction: String, Sendable, Equatable {
    case stage, unstage, discard
}

public enum GitError: Error, Sendable, Equatable {
    case unavailable
    case notRepository
    case timedOut
    case failed(Int32)
    case rejected(String)
    case invalidName

    public var detail: String? {
        if case .rejected(let s) = self { return s }
        return nil
    }
}

public protocol GitSource: Sendable {
    func status(repo: String) async throws -> [GitFileChange]
    func diff(repo: String, change: GitFileChange) async throws -> String
    func worktrees(repo: String) async throws -> [GitWorktree]
    func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String
    func branches(repo: String) async throws -> [GitBranch]
    func stage(repo: String, paths: [String]) async throws
    func unstage(repo: String, paths: [String]) async throws
    func apply(repo: String, patch: String, action: GitPatchAction) async throws
    func discard(repo: String, change: GitFileChange) async throws
    func commit(repo: String, message: String) async throws -> String
    func switchBranch(repo: String, name: String) async throws
    func addWorktree(repo: String, path: String, branch: String) async throws
    func stash(repo: String, name: String, includeUntracked: Bool) async throws
    func numstat(repo: String) async throws -> [String: GitNumstat]
    func root(repo: String) async -> String
    func head(repo: String) async -> String
    func headMessage(repo: String) async -> String
    func stamp(repo: String, change: GitFileChange) async -> String
    func discardGroup(repo: String, change: GitFileChange, staged: Bool, seen: String) async throws
    func markResolved(repo: String, path: String) async throws
}

extension GitSource {
    public func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String {
        try await diff(repo: repo, change: change)
    }
    public func branches(repo: String) async throws -> [GitBranch] { throw GitError.unavailable }
    public func stage(repo: String, paths: [String]) async throws { throw GitError.unavailable }
    public func unstage(repo: String, paths: [String]) async throws { throw GitError.unavailable }
    public func apply(repo: String, patch: String, action: GitPatchAction) async throws { throw GitError.unavailable }
    public func discard(repo: String, change: GitFileChange) async throws { throw GitError.unavailable }
    public func commit(repo: String, message: String) async throws -> String { throw GitError.unavailable }
    public func switchBranch(repo: String, name: String) async throws { throw GitError.unavailable }
    public func addWorktree(repo: String, path: String, branch: String) async throws { throw GitError.unavailable }
    public func stash(repo: String, name: String, includeUntracked: Bool) async throws { throw GitError.unavailable }
    public func numstat(repo: String) async throws -> [String: GitNumstat] { [:] }
    public func root(repo: String) async -> String { repo }
    public func head(repo: String) async -> String { "" }
    public func headMessage(repo: String) async -> String { "" }
    public func stamp(repo: String, change: GitFileChange) async -> String { "" }
    public func discardGroup(repo: String, change: GitFileChange, staged: Bool, seen: String) async throws { throw GitError.unavailable }
    public func markResolved(repo: String, path: String) async throws { throw GitError.unavailable }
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
