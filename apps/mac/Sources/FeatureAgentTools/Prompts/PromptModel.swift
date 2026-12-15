import Foundation

public struct Prompt: Sendable, Equatable, Codable, Identifiable {
    public var id: String
    public var title: String
    public var body: String
    public var scope: String
    public var updatedAt: Double

    public init(id: String, title: String, body: String, scope: String = PromptRules.scopeAll, updatedAt: Double = 0) {
        self.id = id
        self.title = title
        self.body = body
        self.scope = scope
        self.updatedAt = updatedAt
    }
}

public struct PromptDraft: Sendable, Equatable {
    public var title: String
    public var body: String
    public var scope: String

    public init(title: String = "", body: String = "", scope: String = PromptRules.scopeAll) {
        self.title = title
        self.body = body
        self.scope = scope
    }
}

public enum PromptError: String, Error, Sendable, Equatable {
    case title = "invalid-title"
    case body = "invalid-body"
    case scope = "invalid-scope"
    case tooMany = "too-many"
    case notFound = "not-found"
    case io

    public var key: String {
        switch self {
        case .title: "tools.prompt.err.title"
        case .body: "tools.prompt.err.body"
        case .scope: "tools.prompt.err.scope"
        case .tooMany: "tools.prompt.err.tooMany"
        case .notFound: "tools.prompt.err.notFound"
        case .io: "tools.prompt.err.io"
        }
    }
}

public struct PromptVars: Sendable, Equatable {
    public var branch: String?
    public var project: String?
    public var cwd: String?

    public init(branch: String? = nil, project: String? = nil, cwd: String? = nil) {
        self.branch = branch
        self.project = project
        self.cwd = cwd
    }

    func value(_ name: String) -> String? {
        let v: String? = switch name {
        case "branch": branch
        case "project": project
        default: cwd
        }
        guard let v, !v.isEmpty else { return nil }
        return v
    }
}

public enum PromptRules {
    public static let scopeAll = "all"
    public static let maxItems = 200
    public static let maxTitle = 80
    public static let maxBody = 4000
    public static let maxScope = 4096
    static let varNames = ["branch", "project", "cwd"]

    static func isControl(_ s: Unicode.Scalar) -> Bool {
        switch s.value {
        case 0...8, 0xB, 0xC, 0xE...0x1F, 0x7F...0x9F: true
        default: false
        }
    }

    public static func hasControlChars(_ s: String) -> Bool { s.unicodeScalars.contains(where: isControl) }

    public static func stripControlChars(_ s: String) -> String {
        var v = String.UnicodeScalarView()
        v.append(contentsOf: s.unicodeScalars.filter { !isControl($0) })
        return String(v)
    }

    public static func normalizeBody(_ s: String) -> String {
        s.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
    }

    static func isAbsolute(_ s: String) -> Bool {
        let c = Array(s)
        if c.count >= 3, c[0].isASCII, c[0].isLetter, c[1] == ":", c[2] == "\\" || c[2] == "/" { return true }
        return s.hasPrefix("/") || s.hasPrefix("\\\\")
    }

    public static func fits(_ d: PromptDraft) -> PromptError? {
        let title = d.title.trimmingCharacters(in: .whitespacesAndNewlines)
        if title.isEmpty || title.utf16.count > maxTitle { return .title }
        if d.body.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || d.body.utf16.count > maxBody || hasControlChars(d.body) {
            return .body
        }
        if d.scope != scopeAll, d.scope.utf16.count > maxScope || !isAbsolute(d.scope) { return .scope }
        return nil
    }

    public static func clean(_ d: PromptDraft) -> PromptDraft {
        PromptDraft(title: d.title.trimmingCharacters(in: .whitespacesAndNewlines), body: normalizeBody(d.body), scope: d.scope.trimmingCharacters(in: .whitespaces).isEmpty ? scopeAll : d.scope.trimmingCharacters(in: .whitespaces))
    }

    public static func autoTitle(_ text: String) -> String {
        let line = text.split(whereSeparator: \.isNewline).first { !$0.trimmingCharacters(in: .whitespaces).isEmpty }.map(String.init) ?? ""
        let flat = line.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        return flat.count > 60 ? String(flat.prefix(59)) + "…" : flat
    }

    static func normPath(_ p: String) -> String {
        var s = p.replacingOccurrences(of: "\\", with: "/")
        while s.count > 1, s.hasSuffix("/") { s.removeLast() }
        let c = Array(s)
        if c.count >= 2, c[0].isASCII, c[0].isLetter, c[1] == ":" { return s.lowercased() }
        return s
    }

    public static func scopeMatches(_ scope: String, cwd: String?) -> Bool {
        if scope == scopeAll { return true }
        guard let cwd, !cwd.isEmpty else { return false }
        let (a, b) = (normPath(scope), normPath(cwd))
        return b == a || b.hasPrefix(a + "/")
    }

    public static func fold(_ s: String) -> String {
        var v = String.UnicodeScalarView()
        v.append(contentsOf: s.lowercased().decomposedStringWithCanonicalMapping.unicodeScalars.filter { $0.properties.generalCategory != .nonspacingMark })
        return String(v).replacingOccurrences(of: "đ", with: "d")
    }

    public static func visible(_ prompts: [Prompt], query: String, cwd: String?) -> [Prompt] {
        let tokens = fold(query.trimmingCharacters(in: .whitespacesAndNewlines)).split(separator: " ").map(String.init)
        return prompts.filter { p in
            guard scopeMatches(p.scope, cwd: cwd) else { return false }
            let hay = fold(p.title + " " + p.body)
            return tokens.allSatisfy { hay.contains($0) }
        }
    }

    static func varAt(_ chars: [Character], _ i: Int) -> String? {
        guard chars[i] == "{" else { return nil }
        for name in varNames {
            let pat = Array("{\(name)}")
            if i + pat.count <= chars.count, Array(chars[i..<(i + pat.count)]) == pat { return name }
        }
        return nil
    }

    public static func usedVars(_ body: String) -> [String] {
        let c = Array(body)
        var out: [String] = []
        for i in c.indices {
            if let n = varAt(c, i), !out.contains(n) { out.append(n) }
        }
        return out
    }

    public static func expandVars(_ body: String, _ vars: PromptVars) -> (text: String, missing: [String]) {
        let c = Array(body)
        var text = ""
        var missing: [String] = []
        var i = 0
        while i < c.count {
            guard let name = varAt(c, i) else {
                text.append(c[i])
                i += 1
                continue
            }
            let width = name.count + 2
            if let v = vars.value(name) {
                text += v
            } else {
                text += String(c[i..<(i + width)])
                if !missing.contains(name) { missing.append(name) }
            }
            i += width
        }
        return (text, missing)
    }
}
