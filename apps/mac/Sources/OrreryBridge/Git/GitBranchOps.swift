import Foundation

public protocol GitBranchOperating: Sendable {
    func fetch(repo: String) async throws
    func updateBranch(repo: String, name: String, current: Bool) async throws
    func createBranch(repo: String, name: String, base: String, checkout: Bool) async throws
    func deleteBranch(repo: String, name: String) async throws
}

extension ProcessGitSource: GitBranchOperating {
    static let fetchTimeout: TimeInterval = 120

    public func fetch(repo: String) async throws {
        try await write(Self.fetchArgs, repo: repo, limit: Self.fetchTimeout)
    }

    public func updateBranch(repo: String, name: String, current: Bool) async throws {
        guard GitRefName.isValid(name) else { throw GitError.invalidName }
        if current {
            try await write(Self.pullArgs, repo: repo, limit: Self.fetchTimeout)
            return
        }
        let remote = try await write(Self.configArgs("branch.\(name).remote"), repo: repo).trimmingCharacters(in: .whitespacesAndNewlines)
        let merge = try await write(Self.configArgs("branch.\(name).merge"), repo: repo).trimmingCharacters(in: .whitespacesAndNewlines)
        guard Self.upstreamOk(remote: remote, merge: merge) else { throw GitError.rejected("no upstream") }
        try await write(Self.fastForwardArgs(remote: remote, merge: merge, name: name), repo: repo, limit: Self.fetchTimeout)
    }

    public func createBranch(repo: String, name: String, base: String, checkout: Bool) async throws {
        guard GitRefName.isValid(name), !base.isEmpty, !base.hasPrefix("-") else { throw GitError.invalidName }
        try await write(Self.createArgs(name: name, base: base, checkout: checkout), repo: repo)
    }

    public func deleteBranch(repo: String, name: String) async throws {
        guard GitRefName.isValid(name) else { throw GitError.invalidName }
        try await write(Self.deleteArgs(name), repo: repo)
    }

    static let fetchArgs = ["fetch", "--all", "--prune"]
    static let pullArgs = ["pull", "--ff-only"]
    static func configArgs(_ key: String) -> [String] { ["config", "--get", key] }

    static func upstreamOk(remote: String, merge: String) -> Bool {
        !remote.isEmpty && remote != "." && !remote.hasPrefix("-") && merge.hasPrefix("refs/heads/") && merge.count > "refs/heads/".count && !merge.contains(":") && !merge.contains(where: \.isWhitespace)
    }

    static func fastForwardArgs(remote: String, merge: String, name: String) -> [String] {
        ["fetch", remote, "\(merge):refs/heads/\(name)"]
    }

    static func createArgs(name: String, base: String, checkout: Bool) -> [String] {
        checkout ? ["switch", "-c", name, base] : ["branch", name, base]
    }

    static func deleteArgs(_ name: String) -> [String] { ["branch", "-d", "--", name] }
}
