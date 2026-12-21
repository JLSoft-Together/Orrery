import Foundation

public struct PromptHit: Sendable, Equatable, Decodable, Identifiable {
    public let sessionId: String
    public let cwd: String
    public let cwdExists: Bool
    public let startedAt: String?
    public let lastAt: String
    public let gitBranch: String?
    public let title: String?
    public let matches: Int
    public let snippets: [String]
    public var id: String { sessionId }

    public init(sessionId: String, cwd: String, cwdExists: Bool = true, startedAt: String? = nil, lastAt: String, gitBranch: String? = nil, title: String? = nil, matches: Int, snippets: [String]) {
        self.sessionId = sessionId
        self.cwd = cwd
        self.cwdExists = cwdExists
        self.startedAt = startedAt
        self.lastAt = lastAt
        self.gitBranch = gitBranch
        self.title = title
        self.matches = matches
        self.snippets = snippets
    }
}

public struct PromptSearchResult: Sendable, Equatable, Decodable {
    public let searchId: String
    public let hits: [PromptHit]
    public let filesDone: Int
    public let filesTotal: Int
    public let state: String?

    public static func decode(_ text: String?) -> PromptSearchResult? {
        guard let text else { return nil }
        return try? JSONDecoder().decode(PromptSearchResult.self, from: Data(text.utf8))
    }
}

public enum PromptHighlight {
    public struct Segment: Sendable, Equatable {
        public let text: String
        public let hit: Bool
    }

    public static func terms(_ query: String) -> [String] {
        var seen: [String] = []
        for raw in fold(String(query.prefix(200))).split(whereSeparator: \.isWhitespace) {
            let t = String(raw)
            if !seen.contains(t) { seen.append(t) }
        }
        return Array(seen.prefix(8))
    }

    public static func segments(_ text: String, terms: [String]) -> [Segment] {
        let chars = Array(text)
        let lower = chars.map { fold(String($0)) }
        guard !terms.isEmpty, lower.allSatisfy({ $0.count == 1 }) else { return [Segment(text: text, hit: false)] }
        let flat = lower.map { $0.first! }
        var marks = [Bool](repeating: false, count: chars.count)
        for term in terms {
            let t = Array(term)
            guard !t.isEmpty, t.count <= flat.count else { continue }
            var i = 0
            while i + t.count <= flat.count {
                if Array(flat[i..<i + t.count]) == t {
                    for k in i..<i + t.count { marks[k] = true }
                    i += t.count
                } else {
                    i += 1
                }
            }
        }
        var out: [Segment] = []
        var i = 0
        while i < chars.count {
            var j = i
            while j < chars.count, marks[j] == marks[i] { j += 1 }
            out.append(Segment(text: String(chars[i..<j]), hit: marks[i]))
            i = j
        }
        return out.isEmpty ? [Segment(text: text, hit: false)] : out
    }

    static func fold(_ s: String) -> String {
        s.precomposedStringWithCanonicalMapping.lowercased()
    }
}
