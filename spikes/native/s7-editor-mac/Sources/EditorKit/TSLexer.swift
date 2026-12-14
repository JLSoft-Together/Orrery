enum TokenKind: UInt8, Sendable {
    case plain = 0
    case keyword
    case string
    case comment
    case number
    case type
    case function
}

struct Span: Sendable, Equatable {
    var location: Int32
    var length: Int32
    var kind: TokenKind
}

enum LexState: UInt8, Sendable {
    case normal = 0
    case blockComment = 1
    case template = 2
    case unknown = 255
}

enum TSLexer {
    static let keywords: Set<String> = [
        "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
        "else", "enum", "export", "extends", "false", "finally", "for", "function", "if", "import",
        "in", "instanceof", "new", "null", "return", "super", "switch", "this", "throw", "true", "try",
        "typeof", "var", "void", "while", "with", "yield", "let", "static", "async", "await", "of",
        "interface", "type", "implements", "private", "public", "protected", "readonly", "as",
        "abstract", "declare", "namespace", "module", "from", "get", "set", "undefined",
    ]

    private static let keywordTable: [[UInt16]: Bool] = {
        var table: [[UInt16]: Bool] = [:]
        for word in keywords { table[Array(word.utf16)] = true }
        return table
    }()

    @inline(__always) private static func isIdentStart(_ c: UInt16) -> Bool {
        (c >= 97 && c <= 122) || (c >= 65 && c <= 90) || c == 95 || c == 36 || c > 127
    }

    @inline(__always) private static func isIdentPart(_ c: UInt16) -> Bool {
        isIdentStart(c) || (c >= 48 && c <= 57)
    }

    @inline(__always) private static func isDigit(_ c: UInt16) -> Bool { c >= 48 && c <= 57 }

    static func lex(
        _ line: UnsafeBufferPointer<UInt16>,
        start: LexState,
        spans: inout [Span]
    ) -> LexState {
        var state = start
        var i = 0
        let n = line.count
        func emit(_ from: Int, _ to: Int, _ kind: TokenKind) {
            spans.append(Span(location: Int32(from), length: Int32(to - from), kind: kind))
        }
        if state == .blockComment {
            let begin = 0
            while i < n {
                if line[i] == 42, i + 1 < n, line[i + 1] == 47 {
                    i += 2
                    state = .normal
                    break
                }
                i += 1
            }
            emit(begin, i, .comment)
        } else if state == .template {
            let begin = 0
            var closed = false
            while i < n {
                let c = line[i]
                if c == 92 { i += 2; continue }
                if c == 96 { i += 1; closed = true; break }
                i += 1
            }
            if i > n { i = n }
            if closed { state = .normal }
            emit(begin, i, .string)
        }
        while i < n {
            let c = line[i]
            if c == 32 || c == 9 { i += 1; continue }
            if c == 47, i + 1 < n {
                let d = line[i + 1]
                if d == 47 {
                    emit(i, n, .comment)
                    return state
                }
                if d == 42 {
                    let begin = i
                    i += 2
                    var closed = false
                    while i < n {
                        if line[i] == 42, i + 1 < n, line[i + 1] == 47 {
                            i += 2
                            closed = true
                            break
                        }
                        i += 1
                    }
                    emit(begin, i, .comment)
                    if !closed { return .blockComment }
                    continue
                }
            }
            if c == 34 || c == 39 {
                let begin = i
                i += 1
                while i < n {
                    let e = line[i]
                    if e == 92 { i += 2; continue }
                    if e == c { i += 1; break }
                    i += 1
                }
                if i > n { i = n }
                emit(begin, i, .string)
                continue
            }
            if c == 96 {
                let begin = i
                i += 1
                var closed = false
                while i < n {
                    let e = line[i]
                    if e == 92 { i += 2; continue }
                    if e == 96 { i += 1; closed = true; break }
                    i += 1
                }
                if i > n { i = n }
                emit(begin, i, .string)
                if !closed { return .template }
                continue
            }
            if isDigit(c) {
                let begin = i
                i += 1
                while i < n, isIdentPart(line[i]) || line[i] == 46 { i += 1 }
                emit(begin, i, .number)
                continue
            }
            if isIdentStart(c) {
                let begin = i
                i += 1
                while i < n, isIdentPart(line[i]) { i += 1 }
                let len = i - begin
                if len <= 10 && keywordTable[Array(line[begin..<i])] != nil {
                    emit(begin, i, .keyword)
                } else if c >= 65 && c <= 90 {
                    emit(begin, i, .type)
                } else {
                    var j = i
                    while j < n, line[j] == 32 { j += 1 }
                    if j < n, line[j] == 40 { emit(begin, i, .function) }
                }
                continue
            }
            i += 1
        }
        return state
    }
}
