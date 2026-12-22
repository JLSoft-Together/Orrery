import Foundation

extension ProcessGitSource {
    static let writeCommands: Set<String> = ["add", "restore", "rm", "apply", "clean", "commit", "switch", "worktree", "stash"]
    static let commitTimeout: TimeInterval = 60
    static let worktreeTimeout: TimeInterval = 130

    public func stage(repo: String, paths: [String]) async throws {
        guard !paths.isEmpty else { return }
        try await write(Self.stageArgs(paths), repo: repo)
    }

    public func unstage(repo: String, paths: [String]) async throws {
        guard !paths.isEmpty else { return }
        do {
            try await write(Self.unstageArgs(paths), repo: repo)
        } catch GitError.rejected(_) {
            try await write(Self.unstageFallbackArgs(paths), repo: repo)
        }
    }

    public func apply(repo: String, patch: String, action: GitPatchAction) async throws {
        try await write(Self.applyArgs(action), repo: repo, input: Data(patch.utf8))
    }

    public func discard(repo: String, change: GitFileChange) async throws {
        if change.kind == .untracked {
            try await moveToTrash(repo: repo, path: change.path)
            return
        }
        try await write(Self.discardArgs(change), repo: repo)
    }

    public func commit(repo: String, message: String) async throws -> String {
        let text = message.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { throw GitError.invalidName }
        let out = try await write(Self.commitArgs(text), repo: repo, limit: Self.commitTimeout)
        return GitParse.commitSummary(out)
    }

    public func switchBranch(repo: String, name: String) async throws {
        guard GitRefName.isValid(name) else { throw GitError.invalidName }
        try await write(Self.switchArgs(name), repo: repo)
    }

    public func addWorktree(repo: String, path: String, branch: String) async throws {
        guard GitRefName.isValid(branch), path.hasPrefix("/") else { throw GitError.invalidName }
        guard !FileManager.default.fileExists(atPath: path) else { throw GitError.rejected("exists: \(path)") }
        let exists = (try? await branches(repo: repo))?.contains { $0.name == branch } ?? false
        try await write(Self.worktreeAddArgs(path: path, branch: branch, existing: exists), repo: repo, limit: Self.worktreeTimeout)
    }

    public func stash(repo: String, name: String, includeUntracked: Bool) async throws {
        let label = Self.stashLabel(name)
        let out = try await write(Self.stashArgs(label, untracked: includeUntracked), repo: repo, limit: Self.commitTimeout)
        if out.contains("No local changes to save") { throw GitError.rejected("nothing") }
    }

    static func stashLabel(_ name: String) -> String {
        String(name.trimmingCharacters(in: .whitespacesAndNewlines).replacingOccurrences(of: "\n", with: " ").prefix(200))
    }

    static func stashArgs(_ label: String, untracked: Bool) -> [String] {
        var a = ["stash", "push"]
        if untracked { a.append("-u") }
        if !label.isEmpty { a += ["-m", label] }
        return a
    }

    static func stageArgs(_ paths: [String]) -> [String] { ["add", "--"] + paths }
    static func unstageArgs(_ paths: [String]) -> [String] { ["restore", "--staged", "--"] + paths }
    static func unstageFallbackArgs(_ paths: [String]) -> [String] { ["rm", "--cached", "-q", "--"] + paths }
    static func commitArgs(_ message: String) -> [String] { ["commit", "-m", message] }
    static func switchArgs(_ name: String) -> [String] { ["switch", name] }

    static func applyArgs(_ action: GitPatchAction) -> [String] {
        switch action {
        case .stage: ["apply", "--cached", "--whitespace=nowarn", "-"]
        case .unstage: ["apply", "--cached", "--reverse", "--whitespace=nowarn", "-"]
        case .discard: ["apply", "--reverse", "--whitespace=nowarn", "-"]
        }
    }

    static func discardArgs(_ change: GitFileChange) -> [String] {
        change.kind == .untracked ? ["clean", "-f", "-q", "--", change.path] : ["restore", "--worktree", "--", change.path]
    }

    static func worktreeAddArgs(path: String, branch: String, existing: Bool) -> [String] {
        existing ? ["worktree", "add", path, branch] : ["worktree", "add", "-b", branch, path]
    }

    @discardableResult
    func write(_ args: [String], repo: String, input: Data? = nil, limit: TimeInterval? = nil) async throws -> String {
        let top = try await topLevel(repo)
        let r = try await exec(args, repo: top, cap: 1 << 16, input: input, limit: limit ?? timeout)
        guard r.code == 0 else {
            let msg = r.err.split(separator: "\n").prefix(3).joined(separator: "\n")
            throw GitError.rejected(msg.isEmpty ? "git \(args[0]) exit \(r.code)" : msg)
        }
        return String(decoding: r.out, as: UTF8.self)
    }
}
