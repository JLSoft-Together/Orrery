import Foundation
import OrreryBridge
import OrreryUI

public struct DiffComment: Sendable, Equatable, Codable, Identifiable {
    public var id: String
    public var path: String
    public var startLine: Int?
    public var endLine: Int?
    public var snippet: [String]
    public var text: String
    public var stale: Bool
    public var removed: Bool?

    public init(id: String = UUID().uuidString, path: String, startLine: Int?, endLine: Int?, snippet: [String], text: String, stale: Bool = false, removed: Bool? = nil) {
        self.id = id
        self.path = path
        self.startLine = startLine
        self.endLine = endLine
        self.snippet = snippet
        self.text = text
        self.stale = stale
        self.removed = removed
    }

    public var location: String {
        guard let a = startLine else { return path }
        guard let b = endLine, b != a else { return "\(path):\(a)" }
        return "\(path):\(a)-\(b)"
    }
}

public struct CommentTarget: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var target: PaneTarget

    public init(id: String, title: String, target: PaneTarget) {
        self.id = id
        self.title = title
        self.target = target
    }
}

public enum DiffCommentPrompt {
    public static let maxChars = 6000
    public static let snippetLines = 4
    public static let snippetColumns = 200

    public static func snippet(_ lines: [String]) -> [String] {
        lines.prefix(snippetLines).map { String($0.prefix(snippetColumns)) }
    }

    public static func build(_ comments: [DiffComment], repo: String) -> (text: String, included: Int) {
        let name = Format.lastPathComponent(repo) ?? repo
        var text = "Review notes on my uncommitted changes in \(name). Please address each one:\n"
        var included = 0
        for (i, c) in comments.enumerated() {
            var block = "\n\(i + 1). \(c.location)\n"
            for s in c.snippet { block += "   > \(s)\n" }
            block += "   \(c.text.replacingOccurrences(of: "\n", with: "\n   "))\n"
            guard text.count + block.count <= maxChars - 80 else { break }
            text += block
            included += 1
        }
        let rest = comments.count - included
        if rest > 0 { text += "\n(\(rest) more notes not included)\n" }
        return (text, included)
    }

    public static func reconcile(_ comment: DiffComment, texts: [String]) -> Bool {
        guard !comment.snippet.isEmpty else { return false }
        let n = comment.snippet.count
        guard texts.count >= n else { return true }
        for i in 0...(texts.count - n) where texts[i].prefix(snippetColumns) == comment.snippet[0] {
            if Array(texts[i..<(i + n)].map { String($0.prefix(snippetColumns)) }) == comment.snippet { return false }
        }
        return true
    }
}
