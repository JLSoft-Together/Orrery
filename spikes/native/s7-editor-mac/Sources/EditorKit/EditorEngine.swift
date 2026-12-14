import Foundation
import Synchronization

struct LineSpans: Sendable {
    var line: Int
    var start: Int
    var spans: [Span]
}

struct EditEffect: Sendable {
    var firstLine: Int
    var removedLines: Int
    var insertedLines: Int
    var stateChanged: Bool
}

struct EngineState: Sendable {
    var doc: [UInt16]
    var lineStarts: [Int]
    var states: [LexState]
}

final class EditorEngine: Sendable {
    private let box: Mutex<EngineState>

    init(text: String) {
        let doc = Array(text.utf16)
        var s = EngineState(doc: doc, lineStarts: [], states: [])
        Self.rebuild(&s)
        box = Mutex(s)
    }

    private static func rebuild(_ s: inout EngineState) {
        var starts: [Int] = [0]
        starts.reserveCapacity(s.doc.count / 30 + 16)
        s.doc.withUnsafeBufferPointer { p in
            for i in 0..<p.count where p[i] == 10 { starts.append(i + 1) }
        }
        s.lineStarts = starts
        s.states = [LexState](repeating: .unknown, count: starts.count + 1)
        s.states[0] = .normal
    }

    var lineCount: Int { box.withLock { $0.lineStarts.count } }
    var length: Int { box.withLock { $0.doc.count } }

    func line(forOffset offset: Int) -> Int {
        box.withLock { Self.line(in: $0, offset: offset) }
    }

    func lineStart(_ line: Int) -> Int {
        box.withLock { $0.lineStarts[min(max(line, 0), $0.lineStarts.count - 1)] }
    }

    func lineLength(_ line: Int) -> Int {
        box.withLock { s in
            let l = min(max(line, 0), s.lineStarts.count - 1)
            return Self.lineRange(s, l).count
        }
    }

    func maxLineLength() -> Int {
        box.withLock { s in
            var m = 0
            for i in 0..<s.lineStarts.count { m = max(m, Self.lineRange(s, i).count) }
            return m
        }
    }

    func snapshotString() -> String {
        box.withLock { String(decoding: $0.doc, as: UTF16.self) }
    }

    private static func line(in s: EngineState, offset: Int) -> Int {
        var lo = 0
        var hi = s.lineStarts.count - 1
        while lo < hi {
            let mid = (lo + hi + 1) >> 1
            if s.lineStarts[mid] <= offset { lo = mid } else { hi = mid - 1 }
        }
        return lo
    }

    private static func lineRange(_ s: EngineState, _ line: Int) -> Range<Int> {
        let begin = s.lineStarts[line]
        var end = line + 1 < s.lineStarts.count ? s.lineStarts[line + 1] : s.doc.count
        if end > begin, s.doc[end - 1] == 10 { end -= 1 }
        return begin..<end
    }

    func applyEdit(range: NSRange, replacement: [UInt16]) -> EditEffect {
        _ = ensureStates(upTo: line(forOffset: range.location))
        return box.withLock { s in
            let firstLine = Self.line(in: s, offset: range.location)
            let lastLine = Self.line(in: s, offset: max(range.location, range.location + range.length))
            let removed = lastLine - firstLine + 1
            let oldEndState = lastLine + 1 < s.states.count ? s.states[lastLine + 1] : .unknown
            s.doc.replaceSubrange(range.location..<(range.location + range.length), with: replacement)
            let delta = replacement.count - range.length

            var newStarts: [Int] = []
            let base = range.location
            for (i, c) in replacement.enumerated() where c == 10 { newStarts.append(base + i + 1) }
            let insertedLines = newStarts.count + 1
            var tail = Array(s.lineStarts[(lastLine + 1)...])
            if delta != 0 { for i in tail.indices { tail[i] += delta } }
            s.lineStarts.replaceSubrange((firstLine + 1)..., with: newStarts + tail)

            var newStates = [LexState](repeating: .unknown, count: insertedLines)
            let keepTail = Array(s.states[(lastLine + 1)...])
            newStates[0] = s.states[firstLine]
            s.states.replaceSubrange(firstLine..., with: newStates + keepTail)

            var cur = s.states[firstLine]
            var spans: [Span] = []
            for l in firstLine..<(firstLine + insertedLines) {
                spans.removeAll(keepingCapacity: true)
                let r = Self.lineRange(s, l)
                cur = s.doc.withUnsafeBufferPointer { p in
                    TSLexer.lex(UnsafeBufferPointer(rebasing: p[r]), start: cur, spans: &spans)
                }
                s.states[l + 1] = cur
            }
            let changed = cur != oldEndState
            if changed {
                let from = firstLine + insertedLines + 1
                if from < s.states.count {
                    for i in from..<s.states.count { s.states[i] = .unknown }
                }
            }
            return EditEffect(
                firstLine: firstLine, removedLines: removed, insertedLines: insertedLines, stateChanged: changed)
        }
    }

    func ensureStates(upTo line: Int, chunk: Int = 512) -> Bool {
        var done = false
        while !done {
            done = box.withLock { s in
                var i = 0
                let target = min(line, s.lineStarts.count - 1)
                var k = target
                while k > 0, s.states[k] == .unknown { k -= 1 }
                i = k
                var budget = chunk
                var spans: [Span] = []
                while i < target, budget > 0 {
                    spans.removeAll(keepingCapacity: true)
                    let r = Self.lineRange(s, i)
                    let st = s.states[i]
                    let end = s.doc.withUnsafeBufferPointer { p in
                        TSLexer.lex(UnsafeBufferPointer(rebasing: p[r]), start: st, spans: &spans)
                    }
                    s.states[i + 1] = end
                    i += 1
                    budget -= 1
                }
                return i >= target
            }
        }
        return true
    }

    func spans(lines: Range<Int>) -> [LineSpans] {
        _ = ensureStates(upTo: lines.lowerBound)
        return box.withLock { s in
            var out: [LineSpans] = []
            let upper = min(lines.upperBound, s.lineStarts.count)
            var cur = s.states[lines.lowerBound]
            var l = lines.lowerBound
            while l < upper {
                var spans: [Span] = []
                let r = Self.lineRange(s, l)
                let st = cur
                cur = s.doc.withUnsafeBufferPointer { p in
                    TSLexer.lex(UnsafeBufferPointer(rebasing: p[r]), start: st, spans: &spans)
                }
                if s.states[l + 1] == .unknown { s.states[l + 1] = cur }
                out.append(LineSpans(line: l, start: s.lineStarts[l], spans: spans))
                l += 1
            }
            return out
        }
    }

    func fullStatePass() {
        _ = ensureStates(upTo: lineCount - 1)
    }

    func matches(pattern: String, options: NSRegularExpression.Options) throws -> [NSRange] {
        let re = try NSRegularExpression(pattern: pattern, options: options)
        let text = snapshotString()
        return re.matches(in: text, range: NSRange(location: 0, length: (text as NSString).length)).map(\.range)
    }
}
