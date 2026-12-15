import Foundation

extension SyntaxTokenizer {
    static let literalWords: Set<String> = ["true", "false", "null", "yes", "no", "on", "off", "~"]

    static func json(_ b: [UInt8]) -> [SyntaxSpan] {
        var spans: [SyntaxSpan] = []
        let n = b.count
        var i = 0
        while i < n {
            let c = b[i]
            if c == 0x22 {
                let e = closing(b, quote: 0x22, from: i + 1) ?? (n - 1)
                var k = e + 1
                while k < n, b[k] == 0x20 { k += 1 }
                spans.append(SyntaxSpan(i, e + 1, k < n && b[k] == 0x3a ? .key : .string))
                i = e + 1
            } else if isDigit(c) || (c == 0x2d && i + 1 < n && isDigit(b[i + 1])) {
                var j = i + 1
                while j < n, isDigit(b[j]) || b[j] == 0x2e || b[j] == 0x65 || b[j] == 0x45 || b[j] == 0x2b || b[j] == 0x2d { j += 1 }
                spans.append(SyntaxSpan(i, j, .number))
                i = j
            } else if isIdentStart(c) {
                var j = i + 1
                while j < n, isIdent(b[j]) { j += 1 }
                if literalWords.contains(String(decoding: b[i..<j], as: UTF8.self)) { spans.append(SyntaxSpan(i, j, .keyword)) }
                i = j
            } else {
                i += 1
            }
        }
        return spans
    }

    static func yaml(_ b: [UInt8]) -> [SyntaxSpan] {
        let n = b.count
        var i = 0
        while i < n, b[i] == 0x20 { i += 1 }
        if i < n, b[i] == 0x23 { return [SyntaxSpan(i, n, .comment)] }
        if i + 2 < n, b[i] == 0x2d, b[i + 1] == 0x2d, b[i + 2] == 0x2d { return [SyntaxSpan(i, n, .comment)] }
        var spans: [SyntaxSpan] = []
        if i + 1 < n, b[i] == 0x2d, b[i + 1] == 0x20 {
            spans.append(SyntaxSpan(i, i + 1, .keyword))
            i += 2
        }
        var k = i
        while k < n, b[k] != 0x3a, b[k] != 0x22, b[k] != 0x27, b[k] != 0x23 { k += 1 }
        if k < n, k > i, b[k] == 0x3a, k + 1 == n || b[k + 1] == 0x20 {
            spans.append(SyntaxSpan(i, k, .key))
            i = k + 1
        }
        while i < n {
            let c = b[i]
            if c == 0x23, i == 0 || b[i - 1] == 0x20 {
                spans.append(SyntaxSpan(i, n, .comment))
                break
            }
            if c == 0x22 || c == 0x27 {
                let e = closing(b, quote: c, from: i + 1) ?? (n - 1)
                spans.append(SyntaxSpan(i, e + 1, .string))
                i = e + 1
                continue
            }
            if c != 0x20 {
                var j = i
                while j < n, b[j] != 0x20, b[j] != 0x2c, b[j] != 0x5d, b[j] != 0x7d { j += 1 }
                let w = String(decoding: b[i..<j], as: UTF8.self)
                if literalWords.contains(w.lowercased()) {
                    spans.append(SyntaxSpan(i, j, .keyword))
                } else if Double(w) != nil {
                    spans.append(SyntaxSpan(i, j, .number))
                }
                i = max(j, i + 1)
                continue
            }
            i += 1
        }
        return spans
    }

    static func markdown(_ b: [UInt8], state: UInt8) -> ([SyntaxSpan], UInt8) {
        let n = b.count
        var i = 0
        while i < n, b[i] == 0x20 { i += 1 }
        let fence = i + 2 < n && b[i] == 0x60 && b[i + 1] == 0x60 && b[i + 2] == 0x60
        if state == SyntaxState.fence {
            return fence ? ([SyntaxSpan(0, n, .comment)], SyntaxState.normal) : ([SyntaxSpan(0, n, .string)], SyntaxState.fence)
        }
        if fence { return ([SyntaxSpan(0, n, .comment)], SyntaxState.fence) }
        if i < n, b[i] == 0x23 { return ([SyntaxSpan(i, n, .keyword)], SyntaxState.normal) }
        if i < n, b[i] == 0x3e { return ([SyntaxSpan(i, n, .comment)], SyntaxState.normal) }
        var spans: [SyntaxSpan] = []
        if i + 1 < n, b[i] == 0x2d || b[i] == 0x2a || b[i] == 0x2b, b[i + 1] == 0x20 {
            spans.append(SyntaxSpan(i, i + 1, .keyword))
            i += 2
        } else {
            var j = i
            while j < n, isDigit(b[j]) { j += 1 }
            if j > i, j + 1 < n, b[j] == 0x2e, b[j + 1] == 0x20 {
                spans.append(SyntaxSpan(i, j + 1, .keyword))
                i = j + 2
            }
        }
        while i < n {
            if b[i] == 0x60, let e = closing(b, quote: 0x60, from: i + 1) {
                spans.append(SyntaxSpan(i, e + 1, .string))
                i = e + 1
            } else if b[i] == 0x5d, i + 1 < n, b[i + 1] == 0x28, let e = find(b, [0x29], from: i + 2) {
                spans.append(SyntaxSpan(i + 1, e + 1, .function))
                i = e + 1
            } else {
                i += 1
            }
        }
        return (spans, SyntaxState.normal)
    }
}
