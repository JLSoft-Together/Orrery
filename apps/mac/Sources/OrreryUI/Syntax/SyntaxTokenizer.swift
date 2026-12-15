import Foundation

public enum SyntaxTokenizer {
    public static let maxLineBytes = 4000

    public static func tokenize(_ line: String, _ language: SyntaxLanguage, state: UInt8 = SyntaxState.normal) -> (spans: [SyntaxSpan], state: UInt8) {
        let b = Array(line.utf8)
        if b.count > maxLineBytes { return ([], state) }
        switch language {
        case .json: return (json(b), SyntaxState.normal)
        case .yaml: return (yaml(b), SyntaxState.normal)
        case .markdown: return markdown(b, state: state)
        default:
            guard let rules = language.rules else { return ([], state) }
            return code(b, rules, state: state)
        }
    }

    public static func states(_ lines: [String], _ language: SyntaxLanguage) -> [UInt8] {
        var out: [UInt8] = []
        out.reserveCapacity(lines.count)
        var s = SyntaxState.normal
        for line in lines {
            out.append(s)
            s = tokenize(line, language, state: s).state
        }
        return out
    }

    static func code(_ b: [UInt8], _ r: SyntaxRules, state start: UInt8) -> ([SyntaxSpan], UInt8) {
        var spans: [SyntaxSpan] = []
        let n = b.count
        var i = 0
        var state = start
        switch state {
        case SyntaxState.block:
            guard let e = find(b, [0x2a, 0x2f], from: 0) else { return ([SyntaxSpan(0, n, .comment)], state) }
            spans.append(SyntaxSpan(0, e + 2, .comment))
            i = e + 2
        case SyntaxState.triple:
            guard let e = find(b, [0x22, 0x22, 0x22], from: 0) else { return ([SyntaxSpan(0, n, .string)], state) }
            spans.append(SyntaxSpan(0, e + 3, .string))
            i = e + 3
        case SyntaxState.template:
            guard let e = closing(b, quote: 0x60, from: 0) else { return ([SyntaxSpan(0, n, .string)], state) }
            spans.append(SyntaxSpan(0, e + 1, .string))
            i = e + 1
        default: break
        }
        state = SyntaxState.normal
        while i < n {
            let c = b[i]
            if c == 0x2f, i + 1 < n, b[i + 1] == 0x2f {
                spans.append(SyntaxSpan(i, n, .comment))
                break
            }
            if c == 0x2f, i + 1 < n, b[i + 1] == 0x2a {
                guard let e = find(b, [0x2a, 0x2f], from: i + 2) else {
                    spans.append(SyntaxSpan(i, n, .comment))
                    state = SyntaxState.block
                    break
                }
                spans.append(SyntaxSpan(i, e + 2, .comment))
                i = e + 2
                continue
            }
            if r.triple, c == 0x22, i + 2 < n, b[i + 1] == 0x22, b[i + 2] == 0x22 {
                guard let e = find(b, [0x22, 0x22, 0x22], from: i + 3) else {
                    spans.append(SyntaxSpan(i, n, .string))
                    state = SyntaxState.triple
                    break
                }
                spans.append(SyntaxSpan(i, e + 3, .string))
                i = e + 3
                continue
            }
            if c == 0x22 || (c == 0x27 && r.single) || (c == 0x60 && r.template) {
                guard let e = closing(b, quote: c, from: i + 1) else {
                    spans.append(SyntaxSpan(i, n, .string))
                    if c == 0x60 { state = SyntaxState.template }
                    break
                }
                spans.append(SyntaxSpan(i, e + 1, .string))
                i = e + 1
                continue
            }
            if c == 0x27, r.macros {
                if i + 2 < n, b[i + 2] == 0x27 || b[i + 1] == 0x5c, let e = closing(b, quote: 0x27, from: i + 1), e - i <= 10 {
                    spans.append(SyntaxSpan(i, e + 1, .string))
                    i = e + 1
                } else {
                    i += 1
                }
                continue
            }
            if isDigit(c), i == 0 || !isIdent(b[i - 1]) {
                var j = i + 1
                while j < n, isIdent(b[j]) || b[j] == 0x2e { j += 1 }
                spans.append(SyntaxSpan(i, j, .number))
                i = j
                continue
            }
            if (c == 0x40 || c == 0x23) && r.attributes, i + 1 < n, isIdentStart(b[i + 1]) {
                var j = i + 1
                while j < n, isIdent(b[j]) { j += 1 }
                spans.append(SyntaxSpan(i, j, .keyword))
                i = j
                continue
            }
            if isIdentStart(c) {
                var j = i + 1
                while j < n, isIdent(b[j]) { j += 1 }
                if let kind = word(b, i, j, r) { spans.append(SyntaxSpan(i, j, kind)) }
                i = j
                continue
            }
            i += 1
        }
        return (spans, state)
    }

    static func word(_ b: [UInt8], _ i: Int, _ j: Int, _ r: SyntaxRules) -> SyntaxKind? {
        let w = String(decoding: b[i..<j], as: UTF8.self)
        if r.keywords.contains(w) { return .keyword }
        var k = j
        while k < b.count, b[k] == 0x20 { k += 1 }
        if k < b.count, b[k] == 0x28 || (r.macros && b[k] == 0x21) { return .function }
        if b[i] >= 0x41 && b[i] <= 0x5a { return .type }
        return nil
    }

    static func find(_ b: [UInt8], _ pattern: [UInt8], from: Int) -> Int? {
        guard pattern.count <= b.count else { return nil }
        var i = from
        while i + pattern.count <= b.count {
            if b[i] == pattern[0] && b[i..<(i + pattern.count)].elementsEqual(pattern) { return i }
            i += 1
        }
        return nil
    }

    static func closing(_ b: [UInt8], quote: UInt8, from: Int) -> Int? {
        var i = from
        while i < b.count {
            if b[i] == 0x5c { i += 2; continue }
            if b[i] == quote { return i }
            i += 1
        }
        return nil
    }

    static func isDigit(_ c: UInt8) -> Bool { c >= 0x30 && c <= 0x39 }
    static func isIdentStart(_ c: UInt8) -> Bool { (c >= 0x41 && c <= 0x5a) || (c >= 0x61 && c <= 0x7a) || c == 0x5f || c == 0x24 || c >= 0x80 }
    static func isIdent(_ c: UInt8) -> Bool { isIdentStart(c) || isDigit(c) }
}
