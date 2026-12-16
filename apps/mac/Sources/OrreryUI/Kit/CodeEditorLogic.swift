import Foundation

public enum EditorIndent {
    public static let tab = "    "

    public static func leading(of text: NSString, at location: Int) -> String {
        let loc = min(max(location, 0), text.length)
        let line = text.lineRange(for: NSRange(location: loc, length: 0))
        var end = line.location
        while end < NSMaxRange(line) {
            let c = text.character(at: end)
            guard c == 0x20 || c == 0x09 else { break }
            end += 1
        }
        return text.substring(with: NSRange(location: line.location, length: end - line.location))
    }

    public static func newline(_ text: NSString, caret: Int) -> String {
        let lead = leading(of: text, at: caret)
        let line = text.lineRange(for: NSRange(location: min(max(caret, 0), text.length), length: 0))
        let column = caret - line.location
        return "\n" + (column < lead.utf16.count ? String(lead.prefix(column)) : lead)
    }

    public static func smartHome(_ text: NSString, caret: Int) -> Int {
        let loc = min(max(caret, 0), text.length)
        let line = text.lineRange(for: NSRange(location: loc, length: 0))
        let first = line.location + leading(of: text, at: loc).utf16.count
        return loc == first ? line.location : first
    }
}

public struct UndoGrouper: Sendable, Equatable {
    public enum Kind: Sendable, Equatable { case insert, delete }

    public static let maxGroups = 500

    private var kind: Kind?
    private var expected = 0
    private var anchor = 0
    private(set) public var composing = false

    public init() {}

    public mutating func reset() {
        kind = nil
        composing = false
    }

    public mutating func endComposition() {
        composing = false
        kind = nil
    }

    public mutating func startsGroup(location: Int, oldLength: Int, newLength: Int, marked: Bool) -> Bool {
        if marked {
            let start = !composing
            composing = true
            kind = nil
            return start
        }
        composing = false
        if oldLength == 0, newLength == 1 {
            let join = kind == .insert && location == expected
            kind = .insert
            expected = location + 1
            return !join
        }
        if newLength == 0, oldLength > 0 {
            let join = kind == .delete && (location + oldLength == anchor || location == anchor)
            kind = .delete
            anchor = location
            expected = location
            return !join
        }
        kind = nil
        expected = location + newLength
        return true
    }

    public mutating func selectionChanged(_ range: NSRange) {
        guard kind != nil else { return }
        if range.length > 0 || range.location != expected { kind = nil }
    }
}

public enum HighlightWindow {
    public static let padding = 3000

    public static func range(visible: NSRange, in text: NSString, padding: Int = HighlightWindow.padding) -> NSRange {
        guard text.length > 0 else { return NSRange(location: 0, length: 0) }
        let lo = max(visible.location - padding, 0)
        let hi = min(NSMaxRange(visible) + padding, text.length)
        let a = text.lineRange(for: NSRange(location: min(lo, text.length - 1), length: 0)).location
        let b = NSMaxRange(text.lineRange(for: NSRange(location: max(min(hi, text.length) - 1, 0), length: 0)))
        return NSRange(location: a, length: max(b - a, 0))
    }

    public static func covers(_ outer: NSRange, _ inner: NSRange) -> Bool {
        inner.location >= outer.location && NSMaxRange(inner) <= NSMaxRange(outer)
    }

    public static func shifted(_ r: NSRange, editedAt location: Int, delta: Int) -> NSRange {
        if r.location >= location { return NSRange(location: max(r.location + delta, 0), length: r.length) }
        if NSMaxRange(r) > location { return NSRange(location: r.location, length: max(r.length + delta, 0)) }
        return r
    }
}

public struct LineIndex: Sendable, Equatable {
    public private(set) var starts: [Int]
    public private(set) var length: Int

    public init(_ text: NSString) {
        let n = text.length
        var s = [0]
        var buf = [unichar](repeating: 0, count: n)
        if n > 0 { text.getCharacters(&buf, range: NSRange(location: 0, length: n)) }
        for i in 0..<n where buf[i] == 10 { s.append(i + 1) }
        starts = s
        length = n
    }

    public var count: Int { starts.count }

    public func line(at offset: Int) -> Int {
        var lo = 0
        var hi = starts.count
        while lo < hi {
            let mid = (lo + hi) / 2
            if starts[mid] <= offset { lo = mid + 1 } else { hi = mid }
        }
        return max(lo - 1, 0)
    }

    public func offset(ofLine line: Int) -> Int { starts[min(max(line, 0), starts.count - 1)] }

    public func lines(in range: NSRange) -> Range<Int> {
        let a = line(at: range.location)
        let b = line(at: max(NSMaxRange(range) - (range.length > 0 ? 1 : 0), range.location))
        return a..<min(b + 1, count)
    }
}

extension LineIndex {
    public mutating func apply(old: NSRange, replacement: NSString) {
        let delta = replacement.length - old.length
        let first = starts.partitionPoint { $0 <= old.location }
        let last = starts.partitionPoint { $0 <= NSMaxRange(old) }
        var added: [Int] = []
        var i = 0
        let n = replacement.length
        while i < n {
            let r = replacement.range(of: "\n", options: .literal, range: NSRange(location: i, length: n - i))
            if r.location == NSNotFound { break }
            added.append(old.location + r.location + 1)
            i = r.location + 1
        }
        for k in last..<starts.count { starts[k] += delta }
        starts.replaceSubrange(first..<last, with: added)
        length += delta
    }
}

extension Array where Element == Int {
    func partitionPoint(_ pred: (Int) -> Bool) -> Int {
        var lo = 0
        var hi = count
        while lo < hi {
            let mid = (lo + hi) / 2
            if pred(self[mid]) { lo = mid + 1 } else { hi = mid }
        }
        return lo
    }
}
