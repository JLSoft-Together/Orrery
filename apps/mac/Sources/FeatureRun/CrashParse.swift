import Foundation

public struct CrashFrame: Sendable, Equatable {
    public var symbol: String
    public var file: String
    public var line: Int
    public var col: Int
}

struct LogRow {
    var tag: String?
    var text: String
    var at: Double
}

enum CrashParse {
    private static func trimStart(_ s: Substring) -> Substring { s.drop(while: \.isWhitespace) }

    private static func token(_ s: Substring) -> (Substring, Substring)? {
        let t = trimStart(s)
        guard let i = t.firstIndex(where: \.isWhitespace) else { return nil }
        return (t[..<i], t[i...])
    }

    private static func digits(_ s: some StringProtocol) -> Bool {
        !s.isEmpty && s.allSatisfy { $0.isASCII && $0.isNumber }
    }

    static func threadtime(_ t: String) -> (String, String)? {
        guard let (date, r1) = token(Substring(t)), let (time, r2) = token(r1), let (pid, r3) = token(r2),
              let (tid, r4) = token(r3), let (lvl, r5) = token(r4) else { return nil }
        let d = Array(date)
        let tm = Array(time)
        let dateOk = d.count == 5 && d[2] == "-" && digits(String(d[0..<2])) && digits(String(d[3..<5]))
        let timeOk = tm.count > 9 && tm[2] == ":" && tm[5] == ":" && tm[8] == "." && digits(String(tm[9...]))
        guard dateOk, timeOk, digits(pid), digits(tid), lvl.count == 1, "VDIWEF".contains(lvl) else { return nil }
        let r = trimStart(r5)
        guard let i = r.firstIndex(of: ":"), i != r.startIndex else { return nil }
        var rest = r[r.index(after: i)...]
        if rest.first == " " { rest = rest.dropFirst() }
        return (r[..<i].trimmingCharacters(in: .whitespaces), String(rest))
    }

    static func brief(_ t: String) -> (String, String)? {
        let a = Array(t)
        guard a.count >= 3, "VDIWEF".contains(a[0]), a[1] == "/" else { return nil }
        let r = Substring(t).dropFirst(2)
        guard let end = r.firstIndex(where: { $0.isWhitespace || $0 == "(" || $0 == ":" }), end != r.startIndex else { return nil }
        var after = trimStart(r[end...])
        if after.first == "(" {
            let p = trimStart(after.dropFirst())
            let n = p.prefix(while: { $0.isASCII && $0.isNumber }).count
            let q = trimStart(p.dropFirst(n))
            guard n > 0, q.first == ")" else { return nil }
            after = trimStart(q.dropFirst())
        }
        guard after.first == ":" else { return nil }
        var rest = after.dropFirst()
        if let f = rest.first, f.isWhitespace { rest = rest.dropFirst() }
        return (String(r[..<end]), String(rest))
    }

    static func row(_ l: RunLogLine) -> LogRow {
        if let t = l.tag, !t.isEmpty { return LogRow(tag: t, text: l.text, at: l.at) }
        if let (tag, text) = threadtime(l.text) ?? brief(l.text) { return LogRow(tag: tag, text: text, at: l.at) }
        return LogRow(tag: nil, text: l.text, at: l.at)
    }

    static func jvmFrame(_ text: String) -> CrashFrame? {
        var r = trimStart(Substring(text))
        guard r.hasPrefix("at") else { return nil }
        r = r.dropFirst(2)
        guard let f = r.first, f.isWhitespace else { return nil }
        r = trimStart(r)
        guard let open = r.firstIndex(of: "(") else { return nil }
        let name = r[..<open]
        let allowed = Set("_$.<>-")
        guard !name.isEmpty, name.allSatisfy({ ($0.isASCII && ($0.isLetter || $0.isNumber)) || allowed.contains($0) }) else { return nil }
        guard let dot = name.lastIndex(of: "."), dot != name.startIndex, name.index(after: dot) != name.endIndex else { return nil }
        let afterOpen = r[r.index(after: open)...]
        guard let close = afterOpen.firstIndex(of: ")") else { return nil }
        let inner = afterOpen[..<close]
        var file = Substring(inner)
        var line = 0
        if let c = inner.firstIndex(of: ":") {
            let n = inner[inner.index(after: c)...]
            guard digits(n) else { return nil }
            file = inner[..<c]
            line = Int(n) ?? 0
        }
        guard !file.contains("(") else { return nil }
        return CrashFrame(symbol: String(name), file: file.trimmingCharacters(in: .whitespaces), line: line, col: 0)
    }

    static func dartFile(_ uri: String) -> String {
        if uri.hasPrefix("package:") {
            let r = String(uri.dropFirst("package:".count))
            if let i = r.firstIndex(of: "/") { return String(r[r.index(after: i)...]) }
            return r
        }
        if uri.hasPrefix("file://") {
            let p = String(uri.dropFirst("file://".count).drop(while: { $0 == "/" }))
            let a = Array(p)
            return a.count > 1 && a[1] == ":" ? p : "/" + p
        }
        return uri
    }

    static func dartFrame(_ text: String) -> CrashFrame? {
        let t = text.trimmingCharacters(in: .whitespaces)
        guard t.hasPrefix("#"), t.hasSuffix(")") else { return nil }
        var r = Substring(t).dropFirst().dropLast()
        let n = r.prefix(while: { $0.isASCII && $0.isNumber }).count
        r = r.dropFirst(n)
        guard n > 0, let f = r.first, f.isWhitespace, let open = r.lastIndex(of: "(") else { return nil }
        let headRaw = r[..<open]
        let head = headRaw.trimmingCharacters(in: .whitespaces)
        var uri = String(r[r.index(after: open)...])
        guard !head.isEmpty, headRaw.last?.isWhitespace == true, !uri.contains(where: \.isWhitespace),
              ["package:", "file://", "dart:"].contains(where: { uri.hasPrefix($0) }) else { return nil }
        var nums: [Int] = []
        while nums.count < 2, let c = uri.lastIndex(of: ":") {
            let d = String(uri[uri.index(after: c)...])
            guard digits(d) else { break }
            nums.append(Int(d) ?? 0)
            uri = String(uri[..<c])
        }
        nums.reverse()
        return CrashFrame(symbol: head, file: dartFile(uri), line: nums.first ?? 0, col: nums.count > 1 ? nums[1] : 0)
    }

    static func splitException(_ text: String) -> (String, String) {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if let i = t.firstIndex(of: ":") {
            let p = t[..<i]
            let ok: (Character) -> Bool = { ($0.isASCII && ($0.isLetter || $0.isNumber)) || "_$. ".contains($0) }
            if !p.isEmpty, p.count <= 60, p.allSatisfy(ok), p.first != " " {
                var rest = t[t.index(after: i)...]
                if let f = rest.first, f.isWhitespace { rest = rest.dropFirst() }
                return (String(p), rest.trimmingCharacters(in: .whitespacesAndNewlines))
            }
        }
        return (t, "")
    }

    static func afterLabel(_ s: String, _ label: String) -> String? {
        let t = trimStart(Substring(s))
        guard t.hasPrefix(label) else { return nil }
        return String(trimStart(t.dropFirst(label.count)))
    }

    static func isMore(_ s: String) -> Bool {
        let t = trimStart(Substring(s))
        guard t.hasPrefix("... ") else { return false }
        let r = t.dropFirst(4)
        let n = r.prefix(while: { $0.isASCII && $0.isNumber }).count
        return n > 0 && r.dropFirst(n).hasPrefix(" more")
    }

    static func flutterText(_ r: LogRow) -> String {
        if let t = r.tag, t != "flutter" { return "\(t): \(r.text)" }
        return r.text
    }

    static func isCloseRule(_ t: String) -> Bool {
        let n = t.prefix(while: { $0 == "═" }).count
        return n >= 20 && t.dropFirst(n).allSatisfy(\.isWhitespace)
    }

    static func flutterOpen(_ t: String) -> String? {
        let p = "══╡ EXCEPTION CAUGHT BY "
        guard t.hasPrefix(p) else { return nil }
        let r = t.dropFirst(p.count)
        guard let range = r.range(of: " ╞"), range.lowerBound != r.startIndex else { return nil }
        return String(r[..<range.lowerBound])
    }

    static func unhandled(_ t: String) -> String? {
        guard let a = t.range(of: "[ERROR:flutter/") else { return nil }
        let r = t[a.lowerBound...]
        guard let close = r.firstIndex(of: "]") else { return nil }
        let after = trimStart(r[r.index(after: close)...])
        let label = "Unhandled Exception:"
        guard after.hasPrefix(label) else { return nil }
        return String(trimStart(after.dropFirst(label.count)))
    }

    static func thrown(_ t: String) -> String? {
        let p = "The following "
        guard t.hasPrefix(p) else { return nil }
        let r = t.dropFirst(p.count)
        let cuts = [" was thrown", " object was thrown"].compactMap { r.range(of: $0)?.lowerBound }.filter { $0 != r.startIndex }
        guard let cut = cuts.min() else { return nil }
        let ex = String(r[..<cut])
        return ex == "assertion" ? "Assertion" : ex
    }
}
