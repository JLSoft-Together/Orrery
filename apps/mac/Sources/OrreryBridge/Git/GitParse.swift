import Foundation

public enum GitParse {
    public static func status(porcelainZ raw: String) -> [GitFileChange] {
        var fields = raw.split(separator: "\0", omittingEmptySubsequences: true).map(String.init)[...]
        var out: [GitFileChange] = []
        while let entry = fields.popFirst() {
            guard entry.count > 3 else { continue }
            let chars = Array(entry)
            let x = chars[0], y = chars[1]
            let path = String(chars[3...])
            let kind = kind(x, y)
            var oldPath: String?
            if x == "R" || x == "C" || y == "R" || y == "C" { oldPath = fields.popFirst() }
            out.append(GitFileChange(path: path, oldPath: oldPath, kind: kind, staged: x != " " && x != "?"))
        }
        return out
    }

    static func kind(_ x: Character, _ y: Character) -> GitChangeKind {
        if x == "?" && y == "?" { return .untracked }
        if x == "U" || y == "U" || (x == "A" && y == "A") || (x == "D" && y == "D") { return .conflicted }
        if x == "R" || y == "R" || x == "C" || y == "C" { return .renamed }
        if x == "D" || y == "D" { return .deleted }
        if x == "A" { return .added }
        if x == "T" || y == "T" { return .typeChanged }
        return .modified
    }

    public static func worktrees(porcelain raw: String) -> [GitWorktree] {
        var out: [GitWorktree] = []
        var current: GitWorktree?
        for line in raw.split(separator: "\n", omittingEmptySubsequences: false) {
            if line.isEmpty {
                if let c = current { out.append(c) }
                current = nil
            } else if line.hasPrefix("worktree ") {
                if let c = current { out.append(c) }
                current = GitWorktree(path: String(line.dropFirst("worktree ".count)))
            } else if line.hasPrefix("branch ") {
                let ref = line.dropFirst("branch ".count)
                current?.branch = ref.hasPrefix("refs/heads/") ? String(ref.dropFirst("refs/heads/".count)) : String(ref)
            } else if line == "bare" {
                current?.bare = true
            } else if line == "detached" {
                current?.detached = true
            }
        }
        if let c = current { out.append(c) }
        return out
    }
}

public enum DiffRowKind: String, Sendable, Equatable {
    case meta, hunk, context, added, removed, note
}

public struct DiffRow: Sendable, Equatable, Identifiable {
    public var id: Int
    public var kind: DiffRowKind
    public var oldLine: Int?
    public var newLine: Int?
    public var text: String
}

public enum DiffParse {
    public static func rows(_ unified: String, limit: Int = 20_000) -> [DiffRow] {
        var rows: [DiffRow] = []
        var old = 0, new = 0
        var inHunk = false
        for raw in unified.split(separator: "\n", omittingEmptySubsequences: false) {
            if rows.count >= limit { break }
            let line = String(raw)
            let id = rows.count
            if line.hasPrefix("@@") {
                inHunk = true
                (old, new) = hunkStart(line)
                rows.append(DiffRow(id: id, kind: .hunk, text: line))
            } else if !inHunk || line.hasPrefix("diff --git") {
                inHunk = false
                if !line.isEmpty { rows.append(DiffRow(id: id, kind: .meta, text: line)) }
            } else if line.hasPrefix("+") {
                rows.append(DiffRow(id: id, kind: .added, newLine: new, text: String(line.dropFirst())))
                new += 1
            } else if line.hasPrefix("-") {
                rows.append(DiffRow(id: id, kind: .removed, oldLine: old, text: String(line.dropFirst())))
                old += 1
            } else if line.hasPrefix("\\") {
                rows.append(DiffRow(id: id, kind: .note, text: line))
            } else if line.hasPrefix(" ") {
                rows.append(DiffRow(id: id, kind: .context, oldLine: old, newLine: new, text: String(line.dropFirst())))
                old += 1
                new += 1
            } else if !line.isEmpty {
                rows.append(DiffRow(id: id, kind: .meta, text: line))
            }
        }
        return rows
    }

    static func hunkStart(_ line: String) -> (Int, Int) {
        let parts = line.split(separator: " ")
        func start(_ p: Substring?) -> Int {
            guard let p else { return 0 }
            return Int(p.dropFirst().split(separator: ",").first ?? "") ?? 0
        }
        return (start(parts.count > 1 ? parts[1] : nil), start(parts.count > 2 ? parts[2] : nil))
    }

    public static func counts(_ rows: [DiffRow]) -> (added: Int, removed: Int) {
        rows.reduce(into: (0, 0)) { acc, r in
            if r.kind == .added { acc.0 += 1 } else if r.kind == .removed { acc.1 += 1 }
        }
    }
}
