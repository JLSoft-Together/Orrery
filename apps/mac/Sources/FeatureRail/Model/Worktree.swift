import Foundation
import OrreryBridge

public struct WorktreeInfo: Sendable, Equatable {
    public var projectKey: String
    public var projectName: String
    public var path: String
    public var linked: Bool
}

public enum WorktreeResolver {
    public static func resolve(_ cwd: String?, fallback: String, gitFile: ((String) -> String?)? = nil, table: WorktreeTable? = nil) -> WorktreeInfo {
        guard let cwd, !cwd.isEmpty else { return WorktreeInfo(projectKey: "", projectName: fallback, path: "", linked: false) }
        if let hit = table?.lookup(cwd) {
            return WorktreeInfo(projectKey: hit.main, projectName: name(hit.main), path: hit.path, linked: hit.linked)
        }
        let sep: Character = cwd.contains("\\") && !cwd.contains("/") ? "\\" : "/"
        let trimmed = cwd.count > 1 && cwd.last == sep ? String(cwd.dropLast()) : cwd
        let parts = trimmed.split(separator: sep, omittingEmptySubsequences: false).map(String.init)
        func join(_ p: ArraySlice<String>) -> String { p.joined(separator: String(sep)) }
        func linked(_ root: String) -> WorktreeInfo {
            WorktreeInfo(projectKey: root, projectName: name(root), path: trimmed, linked: true)
        }
        if let i = marker(parts, ".claude", "worktrees") { return linked(join(parts[..<i])) }
        if let i = marker(parts, ".codex", "worktrees"), parts.count > i + 3 {
            let repo = parts[parts.count - 1]
            return WorktreeInfo(projectKey: "codex:\(repo)", projectName: repo, path: trimmed, linked: true)
        }
        if let i = parts.indices.dropLast().last(where: { parts[$0].hasSuffix("-wt") && parts[$0].count > 3 }) {
            var root = Array(parts[..<i])
            root.append(String(parts[i].dropLast(3)))
            return linked(join(root[...]))
        }
        if let contents = gitFile?(trimmed), let root = mainCheckout(fromGitFile: contents) { return linked(root) }
        return WorktreeInfo(projectKey: trimmed, projectName: name(trimmed), path: trimmed, linked: false)
    }

    public static func mainCheckout(fromGitFile contents: String) -> String? {
        guard let line = contents.split(whereSeparator: \.isNewline).first, line.hasPrefix("gitdir:") else { return nil }
        let dir = line.dropFirst("gitdir:".count).trimmingCharacters(in: .whitespaces)
        guard let r = dir.range(of: "/.git/worktrees/") else { return nil }
        return String(dir[..<r.lowerBound])
    }

    public static func readGitFile(_ path: String) -> String? {
        let url = URL(fileURLWithPath: path).appendingPathComponent(".git")
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: url.path, isDirectory: &isDir), !isDir.boolValue else { return nil }
        return try? String(contentsOf: url, encoding: .utf8)
    }

    static func marker(_ parts: [String], _ a: String, _ b: String) -> Int? {
        guard parts.count > 2 else { return nil }
        return (0..<(parts.count - 2)).last { parts[$0] == a && parts[$0 + 1] == b }
    }

    static func name(_ path: String) -> String {
        path.split(whereSeparator: { $0 == "/" || $0 == "\\" }).last.map(String.init) ?? path
    }
}

public final class GitFileCache: @unchecked Sendable {
    private var cache: [String: String?] = [:]
    private let lock = NSLock()
    private let reader: @Sendable (String) -> String?

    public init(reader: @escaping @Sendable (String) -> String? = { WorktreeResolver.readGitFile($0) }) {
        self.reader = reader
    }

    public func contents(_ path: String) -> String? {
        lock.lock()
        defer { lock.unlock() }
        if let hit = cache[path] { return hit }
        let v = reader(path)
        cache[path] = v
        return v
    }
}
