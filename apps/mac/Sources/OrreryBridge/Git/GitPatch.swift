import Foundation

public struct DiffPatch: Sendable, Equatable {
    public var header: [String]
    public var hunks: [[String]]

    public init(header: [String], hunks: [[String]]) {
        self.header = header
        self.hunks = hunks
    }

    public static func parse(_ unified: String) -> DiffPatch {
        var header: [String] = []
        var hunks: [[String]] = []
        for raw in unified.split(separator: "\n", omittingEmptySubsequences: false) {
            let line = String(raw)
            if line.hasPrefix("@@") {
                hunks.append([line])
            } else if hunks.isEmpty {
                if !line.isEmpty { header.append(line) }
            } else if line.hasPrefix("+") || line.hasPrefix("-") || line.hasPrefix(" ") || line.hasPrefix("\\") {
                hunks[hunks.count - 1].append(line)
            }
        }
        return DiffPatch(header: header, hunks: hunks)
    }

    public var canApply: Bool {
        header.contains { $0.hasPrefix("--- ") } && header.contains { $0.hasPrefix("+++ ") } && !hunks.isEmpty
    }

    public func patch(hunk index: Int) -> String? {
        guard canApply, hunks.indices.contains(index) else { return nil }
        return (header + hunks[index]).joined(separator: "\n") + "\n"
    }

    public func preview(hunk index: Int, max: Int = 12) -> [String] {
        guard hunks.indices.contains(index) else { return [] }
        return Array(hunks[index].dropFirst().prefix(max))
    }
}

public enum GitRefName {
    public static let maxLength = 120

    public static func isValid(_ name: String) -> Bool {
        guard !name.isEmpty, name.count <= maxLength, name != "@", name != "HEAD" else { return false }
        guard !name.hasPrefix("-"), !name.hasPrefix("/"), !name.hasSuffix("/"), !name.hasSuffix("."), !name.hasSuffix(".lock") else { return false }
        guard !name.contains(".."), !name.contains("//"), !name.contains("@{") else { return false }
        let banned: Set<Character> = [" ", "~", "^", ":", "?", "*", "[", "\\", "\t", "\n"]
        guard !name.contains(where: { banned.contains($0) || ($0.asciiValue.map { $0 < 0x20 || $0 == 0x7f } ?? false) }) else { return false }
        return name.split(separator: "/").allSatisfy { !$0.hasPrefix(".") && !$0.isEmpty }
    }

    public static func worktreePath(repo: String, branch: String) -> String {
        let url = URL(fileURLWithPath: repo).standardizedFileURL
        let parent = url.deletingLastPathComponent().path
        let leaf = branch.replacingOccurrences(of: "/", with: "-")
        return "\(parent)/\(url.lastPathComponent)-wt/\(leaf)"
    }
}
