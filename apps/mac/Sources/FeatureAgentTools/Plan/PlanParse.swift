import Foundation

public enum PlanState: Sendable, Equatable {
    case todo, done, partial

    var next: PlanState { self == .done ? .todo : .done }
}

public struct PlanItem: Sendable, Equatable, Identifiable {
    public var line: Int
    public var depth: Int
    public var state: PlanState
    public var text: String

    public var id: Int { line }
}

public struct PlanFile: Sendable, Equatable, Identifiable {
    public var path: String
    public var name: String
    public var mtimeMs: Int64
    public var items: [PlanItem]

    public var id: String { path }
    public var done: Int { items.filter { $0.state == .done }.count }
    public var total: Int { items.count }
}

public enum PlanError: Error, Sendable, Equatable {
    case stale, tooLarge, io

    public var key: String {
        switch self {
        case .stale: "tools.plan.err.stale"
        case .tooLarge: "tools.plan.err.tooLarge"
        case .io: "tools.plan.err.io"
        }
    }
}

public enum PlanParse {
    public static let maxFiles = 80
    public static let maxBytes = 512 * 1024
    static let prefixes = ["plan-", "progress-", "spec-", "todo-"]

    public static func isPlanFile(_ name: String) -> Bool {
        let lower = name.lowercased()
        return prefixes.contains { lower.hasPrefix($0) && lower.hasSuffix(".md") && lower.count >= $0.count + 4 }
    }

    struct Parsed {
        var indent: [Character]
        var mark: Character
        var text: String
    }

    static func isBlank(_ c: Character) -> Bool { c == " " || c == "\t" }

    static func parseItem(_ raw: String) -> Parsed? {
        let chars = Array(raw)
        var i = 0
        while i < chars.count, isBlank(chars[i]) { i += 1 }
        let indent = Array(chars[0..<i])
        guard i < chars.count else { return nil }
        if "-*+".contains(chars[i]) {
            i += 1
        } else {
            let start = i
            while i < chars.count, chars[i].isASCII, chars[i].isNumber { i += 1 }
            guard i > start, i < chars.count, chars[i] == "." || chars[i] == ")" else { return nil }
            i += 1
        }
        let afterBullet = i
        while i < chars.count, isBlank(chars[i]) { i += 1 }
        guard i > afterBullet, i + 2 < chars.count, chars[i] == "[" else { return nil }
        let mark = chars[i + 1]
        guard " xX~".contains(mark), chars[i + 2] == "]" else { return nil }
        var j = i + 3
        let afterBracket = j
        while j < chars.count, isBlank(chars[j]) { j += 1 }
        guard j > afterBracket else { return nil }
        return Parsed(indent: indent, mark: mark, text: String(chars[j...]))
    }

    static func state(of mark: Character) -> PlanState {
        switch mark {
        case " ": .todo
        case "~": .partial
        default: .done
        }
    }

    static func columns(_ indent: [Character]) -> Int {
        indent.reduce(0) { n, c in c == "\t" ? n + 4 - n % 4 : n + 1 }
    }

    static func fence(_ raw: String) -> String? {
        let t = raw.drop { isBlank($0) }
        return ["```", "~~~"].first { t.hasPrefix($0) }
    }

    static func splitKeep(_ text: String) -> [(line: String, term: String)] {
        let s = Array(text.unicodeScalars)
        var out: [(String, String)] = []
        var start = 0
        var i = 0
        func str(_ a: Int, _ b: Int) -> String {
            var v = String.UnicodeScalarView()
            v.append(contentsOf: s[a..<b])
            return String(v)
        }
        while i < s.count {
            var term = 0
            if s[i] == "\r" { term = (i + 1 < s.count && s[i + 1] == "\n") ? 2 : 1 } else if s[i] == "\n" { term = 1 }
            if term == 0 {
                i += 1
                continue
            }
            out.append((str(start, i), str(i, i + term)))
            i += term
            start = i
        }
        out.append((str(start, s.count), ""))
        return out
    }

    public static func parseItems(_ text: String) -> [PlanItem] {
        var items: [PlanItem] = []
        var stack: [Int] = []
        var open: String?
        for (n, part) in splitKeep(text).enumerated() {
            if let f = fence(part.line) {
                if open == nil { open = f } else if open == f { open = nil }
                continue
            }
            if open != nil { continue }
            guard let p = parseItem(part.line) else { continue }
            let col = columns(p.indent)
            while let top = stack.last, top >= col { stack.removeLast() }
            items.append(PlanItem(line: n + 1, depth: stack.count, state: state(of: p.mark), text: p.text.trimmingCharacters(in: .whitespaces)))
            stack.append(col)
        }
        return items
    }

    public static func toggleItem(_ text: String, _ item: PlanItem) throws(PlanError) -> String {
        try flip(text, line: item.line) { p, s in p.text.trimmingCharacters(in: .whitespaces) == item.text && s == item.state }
    }

    public static func toggleLine(_ text: String, line: Int, expectChecked: Bool) throws(PlanError) -> String {
        try flip(text, line: line) { _, s in (s == .done) == expectChecked }
    }

    static func flip(_ text: String, line: Int, accept: (Parsed, PlanState) -> Bool) throws(PlanError) -> String {
        var parts = splitKeep(text)
        guard line >= 1, line <= parts.count, let p = parseItem(parts[line - 1].line) else { throw .stale }
        let s = state(of: p.mark)
        guard accept(p, s) else { throw .stale }
        var chars = Array(parts[line - 1].line)
        guard let open = chars.firstIndex(of: "["), open + 1 < chars.count else { throw .stale }
        chars[open + 1] = s.next == .done ? "x" : " "
        parts[line - 1].line = String(chars)
        return parts.map { $0.line + $0.term }.joined()
    }

    public static func counts(_ items: [PlanItem]) -> (done: Int, total: Int) {
        (items.filter { $0.state == .done }.count, items.count)
    }

    public static func sorted(_ files: [PlanFile]) -> [PlanFile] {
        files.sorted { a, b in
            if a.mtimeMs != b.mtimeMs { return a.mtimeMs > b.mtimeMs }
            let (la, lb) = (a.name.lowercased(), b.name.lowercased())
            return la != lb ? la < lb : a.name < b.name
        }
    }
}
