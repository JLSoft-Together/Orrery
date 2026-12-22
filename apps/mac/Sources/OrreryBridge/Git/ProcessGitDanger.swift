import Foundation

extension ProcessGitSource {
    public static let movedError = "moved"
    public static let markersError = "markers"

    public func root(repo: String) async -> String {
        (try? await topLevel(repo)) ?? repo
    }

    public func head(repo: String) async -> String {
        ((try? await run(["rev-parse", "--verify", "-q", "HEAD"], repo: repo, cap: 1 << 10)) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
    }

    public func headMessage(repo: String) async -> String {
        ((try? await run(["log", "-1", "--format=%B"], repo: repo, cap: 1 << 16)) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
    }

    public func stamp(repo: String, change: GitFileChange) async -> String {
        let top = await root(repo: repo)
        let index = (try? await run(["ls-files", "-s", "-z", "--", change.path], repo: top, cap: 1 << 12)) ?? ""
        let status = (try? await run(["status", "--porcelain=v1", "-z", "--untracked-files=all", "--", change.path], repo: top, cap: 1 << 12)) ?? ""
        let attrs = try? FileManager.default.attributesOfItem(atPath: top + "/" + change.path)
        let size = (attrs?[.size] as? NSNumber)?.int64Value ?? -1
        let mtime = (attrs?[.modificationDate] as? Date)?.timeIntervalSince1970 ?? 0
        return "\(status)|\(index)|\(size)|\(mtime)"
    }

    public func discardGroup(repo: String, change: GitFileChange, staged: Bool, seen: String) async throws {
        guard change.kind != .conflicted, !change.path.hasSuffix("/") else { throw GitError.rejected(Self.movedError) }
        guard await stamp(repo: repo, change: change) == seen else { throw GitError.rejected(Self.movedError) }
        if !staged {
            try await discard(repo: repo, change: change)
            return
        }
        let path = change.path
        if !change.unstaged, change.kind != .deleted { try await moveToTrash(repo: repo, path: path) }
        if [.added, .untracked, .renamed].contains(change.kind) {
            try await write(["rm", "--cached", "-f", "-q", "--", path], repo: repo)
        } else if change.unstaged {
            try await write(["restore", "--staged", "--source=HEAD", "--", path], repo: repo)
        } else {
            try await restoreHead(repo: repo, path: path)
        }
        if change.kind == .renamed, let old = change.oldPath { try await restoreHead(repo: repo, path: old) }
    }

    private func restoreHead(repo: String, path: String) async throws {
        let full = await root(repo: repo) + "/" + path
        let present = (try? FileManager.default.attributesOfItem(atPath: full)) != nil
        try await write(["restore", "--staged"] + (present ? [] : ["--worktree"]) + ["--source=HEAD", "--", path], repo: repo)
    }

    public func markResolved(repo: String, path: String) async throws {
        let top = await root(repo: repo)
        guard let data = try? Data(contentsOf: URL(fileURLWithPath: top + "/" + path)) else {
            throw GitError.rejected("unreadable: \(path)")
        }
        guard !Self.hasMarkers(data) else { throw GitError.rejected(Self.markersError) }
        try await write(["add", "--", path], repo: repo)
    }

    static func hasMarkers(_ data: Data) -> Bool {
        String(decoding: data, as: UTF8.self).split(separator: "\n", omittingEmptySubsequences: false).contains {
            $0.hasPrefix("<<<<<<<") || $0.hasPrefix(">>>>>>>")
        }
    }

    func moveToTrash(repo: String, path: String) async throws {
        let parts = path.split(separator: "/", omittingEmptySubsequences: false)
        guard !path.isEmpty, !path.hasPrefix("/"), !path.hasSuffix("/"), !parts.contains("..") else { throw GitError.invalidName }
        let full = await root(repo: repo) + "/" + path
        guard (try? FileManager.default.attributesOfItem(atPath: full)) != nil else { return }
        do {
            try trash(URL(fileURLWithPath: full))
        } catch {
            throw GitError.rejected("trash: \(path)")
        }
    }
}
