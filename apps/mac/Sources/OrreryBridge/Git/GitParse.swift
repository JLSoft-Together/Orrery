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
            out.append(GitFileChange(path: path, oldPath: oldPath, kind: kind, staged: x != " " && x != "?", unstaged: y != " "))
        }
        return out
    }

    public static func numstat(z raw: String) -> [String: GitNumstat] {
        var out: [String: GitNumstat] = [:]
        for record in raw.split(separator: "\0", omittingEmptySubsequences: true) {
            let cols = record.split(separator: "\t", maxSplits: 2, omittingEmptySubsequences: false)
            guard cols.count == 3 else { continue }
            out[String(cols[2])] = GitNumstat(added: Int(cols[0]) ?? 0, removed: Int(cols[1]) ?? 0)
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

    public static func branches(_ raw: String) -> [GitBranch] {
        raw.split(separator: "\n").compactMap { line in
            guard line.count > 1 else { return nil }
            let current = line.first == "*"
            let name = String(line.dropFirst()).trimmingCharacters(in: .whitespaces)
            return name.isEmpty ? nil : GitBranch(name: name, current: current)
        }
    }

    public static func commitSummary(_ raw: String) -> String {
        let first = raw.split(separator: "\n").first.map(String.init) ?? ""
        guard first.hasPrefix("["), let close = first.firstIndex(of: "]") else { return first }
        let inside = first[first.index(after: first.startIndex)..<close].split(separator: " ")
        let hash = inside.last.map(String.init) ?? ""
        let subject = first[first.index(after: close)...].trimmingCharacters(in: .whitespaces)
        return [hash, subject].filter { !$0.isEmpty }.joined(separator: " ")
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
    public var hunk: Int? = nil
}

public enum DiffParse {
    public static func rows(_ unified: String, limit: Int = 20_000) -> [DiffRow] {
        var rows: [DiffRow] = []
        var old = 0, new = 0
        var inHunk = false
        var hunk = -1
        func add(_ kind: DiffRowKind, old o: Int? = nil, new n: Int? = nil, _ text: String) {
            rows.append(DiffRow(id: rows.count, kind: kind, oldLine: o, newLine: n, text: text, hunk: kind == .meta ? nil : hunk))
        }
        for raw in unified.split(separator: "\n", omittingEmptySubsequences: false) {
            if rows.count >= limit { break }
            let line = String(raw)
            if line.hasPrefix("@@") {
                inHunk = true
                hunk += 1
                (old, new) = hunkStart(line)
                add(.hunk, line)
            } else if !inHunk || line.hasPrefix("diff --git") {
                inHunk = false
                if !line.isEmpty { add(.meta, line) }
            } else if line.hasPrefix("+") {
                add(.added, new: new, String(line.dropFirst()))
                new += 1
            } else if line.hasPrefix("-") {
                add(.removed, old: old, String(line.dropFirst()))
                old += 1
            } else if line.hasPrefix("\\") {
                add(.note, line)
            } else if line.hasPrefix(" ") {
                add(.context, old: old, new: new, String(line.dropFirst()))
                old += 1
                new += 1
            } else if !line.isEmpty {
                add(.meta, line)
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
