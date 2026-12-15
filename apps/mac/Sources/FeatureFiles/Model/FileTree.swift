import Foundation
import OrreryBridge

public struct FileTreeRow: Sendable, Equatable, Identifiable {
    public var entry: FileEntry
    public var depth: Int
    public var expanded: Bool
    public var loading: Bool
    public var id: String { entry.path }
}

public struct FileTreeState: Sendable, Equatable {
    public static let maxRows = 20_000

    public let root: String
    public var children: [String: [FileEntry]] = [:]
    public var expanded: Set<String> = []
    public var loading: Set<String> = []

    public init(root: String) {
        self.root = root
    }

    public func rows() -> [FileTreeRow] {
        var out: [FileTreeRow] = []
        func walk(_ dir: String, depth: Int) {
            for e in children[dir] ?? [] {
                if out.count >= Self.maxRows { return }
                let open = e.isDirectory && expanded.contains(e.path)
                out.append(FileTreeRow(entry: e, depth: depth, expanded: open, loading: loading.contains(e.path)))
                if open { walk(e.path, depth: depth + 1) }
            }
        }
        walk(root, depth: 0)
        return out
    }

    public func relative(_ path: String) -> String {
        path.hasPrefix(root + "/") ? String(path.dropFirst(root.count + 1)) : path
    }
}

public struct TextMatch: Sendable, Equatable {
    public var line: Int
    public var range: Range<Int>
}

public enum TextSearch {
    public static let maxMatches = 5000

    public static func lines(_ text: String) -> [String] {
        text.split(omittingEmptySubsequences: false, whereSeparator: { $0 == "\n" || $0 == "\r\n" }).map(String.init)
    }

    public static func find(_ query: String, in lines: [String], caseSensitive: Bool = false) -> [TextMatch] {
        guard !query.isEmpty else { return [] }
        let options: String.CompareOptions = caseSensitive ? [] : [.caseInsensitive]
        var out: [TextMatch] = []
        for (i, line) in lines.enumerated() {
            var from = line.startIndex
            while from < line.endIndex, let r = line.range(of: query, options: options, range: from..<line.endIndex) {
                let lo = line.distance(from: line.startIndex, to: r.lowerBound)
                out.append(TextMatch(line: i, range: lo..<(lo + line.distance(from: r.lowerBound, to: r.upperBound))))
                if out.count >= maxMatches { return out }
                from = r.upperBound > r.lowerBound ? r.upperBound : line.index(after: r.lowerBound)
            }
        }
        return out
    }
}
