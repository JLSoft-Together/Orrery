import Foundation

extension PromptRules {
    static func isWord(_ c: Character) -> Bool { c.isASCII && (c.isLetter || c.isNumber) || c == "_" }

    static func run(_ t: [Character], from: Int, _ pred: (Character) -> Bool) -> Int {
        var n = 0
        while from + n < t.count, pred(t[from + n]) { n += 1 }
        return n
    }

    static func starts(_ t: [Character], _ i: Int, _ p: String) -> Bool {
        let a = Array(p)
        return i + a.count <= t.count && Array(t[i..<(i + a.count)]) == a
    }

    static func knownToken(_ t: [Character], _ i: Int) -> Bool {
        if i > 0, isWord(t[i - 1]) { return false }
        let alnum: (Character) -> Bool = { $0.isASCII && ($0.isLetter || $0.isNumber) }
        if starts(t, i, "sk-"), run(t, from: i + 3, { isWord($0) || $0 == "-" }) >= 8 { return true }
        if ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"].contains(where: { starts(t, i, $0) }), run(t, from: i + 4, alnum) >= 16 { return true }
        if starts(t, i, "github_pat_"), run(t, from: i + 11, isWord) >= 16 { return true }
        if starts(t, i, "AKIA"), run(t, from: i + 4, { $0.isASCII && ($0.isNumber || $0.isUppercase) }) >= 16 { return true }
        if starts(t, i, "xoxb-") || starts(t, i, "xoxp-"), run(t, from: i + 5, { alnum($0) || $0 == "-" }) >= 8 { return true }
        return false
    }

    static func keyValue(_ t: [Character], _ i: Int) -> Bool {
        let head = String(t[i..<min(t.count, i + 12)]).lowercased()
        guard let key = ["password", "passwd", "secret", "token", "api_key", "api-key", "apikey"].first(where: { head.hasPrefix($0) }) else { return false }
        var j = i + key.count
        j += run(t, from: j, { $0.isWhitespace })
        guard j < t.count, t[j] == ":" || t[j] == "=" else { return false }
        j += 1
        j += run(t, from: j, { $0.isWhitespace })
        return run(t, from: j, { !$0.isWhitespace }) >= 4
    }

    static func runs(_ s: String, _ keep: (Character) -> Bool) -> [String] {
        s.split(omittingEmptySubsequences: true, whereSeparator: { !keep($0) }).map(String.init)
    }

    static func opaque(_ body: String) -> Bool {
        let plain: (Character) -> Bool = { $0.isASCII && ($0.isLetter || $0.isNumber) || $0 == "+" || $0 == "_" || $0 == "=" }
        if runs(body, plain).contains(where: { $0.utf8.count >= 32 }) { return true }
        return runs(body, { plain($0) || $0 == "/" || $0 == "." || $0 == "-" }).contains { r in
            r.utf8.count >= 32 && !r.hasPrefix("/") && r.contains(where: { $0.isASCII && $0.isNumber }) && r.contains(where: { $0.isASCII && $0.isLowercase }) && r.contains(where: { $0.isASCII && $0.isUppercase })
        }
    }

    public static func looksSecret(_ body: String) -> Bool {
        if opaque(body) { return true }
        let t = Array(body)
        return t.indices.contains { knownToken(t, $0) || keyValue(t, $0) }
    }
}
