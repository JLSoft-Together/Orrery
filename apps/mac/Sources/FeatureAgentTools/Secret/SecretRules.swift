import Foundation

enum SecretRules {
    static let placeholders = ["example", "xxx", "changeme", "change_me", "placeholder", "your_", "your-", "yourkey", "dummy", "redacted", "sample", "****", "...", "fake"]
    static let configExt = [".properties", ".ini", ".cfg", ".conf", ".toml", ".yaml", ".yml", ".json", ".xml", ".plist"]
    static let configNames = [".npmrc", ".pypirc", ".netrc", ".git-credentials"]
    static let templateSuffix = [".example", ".sample", ".template", ".dist", ".defaults"]
    static let keywords = ["TOKEN", "SECRET", "PASSWORD", "PASSWD", "PWD", "APIKEY", "API_KEY", "ACCESSKEY", "ACCESS_KEY", "PRIVATEKEY", "PRIVATE_KEY", "AUTH", "CREDENTIAL", "COOKIE", "SESSION"]

    struct TokenRule {
        var kind: SecretKind
        var prefixes: [String]
        var min: Int
        var exact: Bool
    }

    static let tokens = [
        TokenRule(kind: .openai, prefixes: ["sk-"], min: 8, exact: false),
        TokenRule(kind: .github, prefixes: ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"], min: 16, exact: false),
        TokenRule(kind: .slack, prefixes: ["xoxb-", "xoxp-"], min: 8, exact: false),
        TokenRule(kind: .aws, prefixes: ["AKIA"], min: 16, exact: true),
    ]

    static func mask(_ s: String) -> String { String(s.prefix(4)) + "****" }

    static func isWord(_ c: Character) -> Bool { c.isASCII && (c.isLetter || c.isNumber) || c == "_" }

    static func isAlnum(_ c: Character) -> Bool { c.isASCII && (c.isLetter || c.isNumber) }

    static func isSpace(_ c: Character) -> Bool { c.isWhitespace || c == "\u{feff}" }

    static func tokenClass(_ kind: SecretKind, _ prefix: String, _ c: Character) -> Bool {
        switch kind {
        case .openai: isWord(c) || c == "-"
        case .slack: isAlnum(c) || c == "-"
        case .aws: c.isASCII && (c.isNumber || c.isUppercase)
        default: prefix == "github_pat_" ? isWord(c) : isAlnum(c)
        }
    }

    static func hasPrefix(_ t: [Character], _ i: Int, _ p: String) -> Bool {
        let a = Array(p)
        return i + a.count <= t.count && Array(t[i..<(i + a.count)]) == a
    }

    static func tokenEnd(_ t: [Character], _ i: Int) -> (SecretKind, Int, Int)? {
        if i > 0, isWord(t[i - 1]) { return nil }
        for rule in tokens {
            guard let prefix = rule.prefixes.first(where: { hasPrefix(t, i, $0) }) else { continue }
            let start = i + prefix.count
            var j = start
            while j < t.count, tokenClass(rule.kind, prefix, t[j]), !rule.exact || j - start < rule.min { j += 1 }
            if j - start >= rule.min, !rule.exact || j >= t.count || !isWord(t[j]) { return (rule.kind, prefix.count, j) }
        }
        return nil
    }

    static func isPlaceholder(_ value: String) -> Bool {
        let lower = value.lowercased()
        if placeholders.contains(where: { lower.contains($0) }) || lower.hasPrefix("<") { return true }
        return Set(value).count < 5
    }

    static func findTokens(_ t: [Character]) -> [(SecretKind, String)] {
        var out: [(SecretKind, String)] = []
        var i = 0
        while i < t.count {
            guard let (kind, plen, j) = tokenEnd(t, i) else {
                i += 1
                continue
            }
            let value = String(t[i..<j])
            if !isPlaceholder(String(value.dropFirst(plen))) { out.append((kind, value)) }
            i = j
        }
        return out
    }

    static func cloudflare(_ t: [Character]) -> [String] {
        var out: [String] = []
        var i = 0
        while i < t.count {
            guard hasPrefix(t, i, "cfut_") else {
                i += 1
                continue
            }
            let beforeOk = i == 0 || !isWord(t[i - 1])
            var j = i + 5
            while j < t.count, isAlnum(t[j]) || t[j] == "_" || t[j] == "-" { j += 1 }
            let body = String(t[(i + 5)..<j])
            if beforeOk, body.utf8.count >= 16, !isPlaceholder(body) { out.append("cfut_" + body) }
            i = j
        }
        return out
    }

    static func skipSpace(_ t: [Character], _ j: Int) -> Int {
        var k = j
        while k < t.count, isSpace(t[k]) { k += 1 }
        return k
    }

    static func namedSecrets(_ t: [Character]) -> [(String, String)] {
        var out: [(String, String)] = []
        var i = 0
        while i < t.count {
            guard isWord(t[i]) else {
                i += 1
                continue
            }
            let start = i
            while i < t.count, isWord(t[i]) { i += 1 }
            let name = String(t[start..<i])
            let upper = name.uppercased()
            var j = skipSpace(t, i)
            guard keywords.contains(where: { upper.contains($0) }), j < t.count, t[j] == "=" || t[j] == ":" else { continue }
            j = skipSpace(t, j + 1)
            guard j < t.count else { continue }
            var end: Int?
            if t[j] == "\"" || t[j] == "'" {
                if let p = t[(j + 1)...].firstIndex(of: t[j]) { end = p + 1 }
            } else {
                var k = j
                while k < t.count, !isSpace(t[k]), !";&|\"'".contains(t[k]) { k += 1 }
                end = k
            }
            guard let end, end > j else { continue }
            let value = String(t[j..<end])
            i = end
            let count = (upper == "SESSION" || upper == "SESSIONS") && (1...4).contains(value.utf8.count) && value.allSatisfy { $0.isASCII && $0.isNumber }
            if !count { out.append((name, value)) }
        }
        return out
    }

    static func baseName(_ path: String) -> String { (path.replacingOccurrences(of: "\\", with: "/") as NSString).lastPathComponent.lowercased() }

    static func isTemplate(_ path: String) -> Bool { templateSuffix.contains { baseName(path).hasSuffix($0) } }

    static func isEnv(_ path: String) -> Bool {
        let b = baseName(path)
        return b == ".env" || b.hasPrefix(".env.") || b.hasSuffix(".env")
    }

    static func isConfig(_ path: String) -> Bool {
        configNames.contains(baseName(path)) || configExt.contains { baseName(path).hasSuffix($0) }
    }

    static func isReference(_ v: String) -> Bool {
        let lower = v.lowercased()
        if let f = v.first, "$%{[/.@&*".contains(f) { return true }
        return v.contains("(") || lower.hasPrefix("http") || ["process.env", "os.environ", "getenv"].contains { lower.contains($0) }
            || ["true", "false", "null", "none", "nil", "undefined"].contains(lower)
    }

    static func strong(_ v: String) -> Bool {
        let digit = v.contains { $0.isASCII && $0.isNumber }
        let upper = v.contains { $0.isASCII && $0.isUppercase }
        let lower = v.contains { $0.isASCII && $0.isLowercase }
        return digit && (upper || lower) && ((upper && lower) || v.count >= 20)
    }

    static func namedKind(_ path: String, _ value: String) -> SecretKind? {
        var v = value.trimmingCharacters(in: .whitespaces)
        var quoted = false
        if v.count >= 2, let f = v.first, f == "\"" || f == "'", v.last == f {
            quoted = true
            v = String(v.dropFirst().dropLast())
        }
        let n = v.count
        if v.isEmpty || v.contains(where: { $0.isWhitespace }) || isReference(v) || isPlaceholder(v) { return nil }
        if isEnv(path) { return n >= 8 && !v.allSatisfy({ $0.isASCII && $0.isNumber }) ? .env : nil }
        return (isConfig(path) || quoted) && n >= 12 && strong(v) ? .assignment : nil
    }

    static func scanLine(path: String, line: String) -> [(SecretKind, String)] {
        let t = Array(line)
        var out: [(SecretKind, String)] = []
        if line.contains("-----BEGIN"), line.contains("PRIVATE KEY-----"), let r = line.range(of: "-----BEGIN") {
            out.append((.privateKey, mask(String(line[r.lowerBound...]))))
        }
        out += findTokens(t).map { ($0.0, mask($0.1)) }
        out += cloudflare(t).map { (.cloudflare, mask($0)) }
        if out.isEmpty {
            out += namedSecrets(t).compactMap { name, value in namedKind(path, value).map { ($0, mask(name)) } }
        }
        return out
    }
}
