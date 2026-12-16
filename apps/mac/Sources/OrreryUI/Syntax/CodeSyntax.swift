import SwiftUI
import OrreryBridge

public final class CodeSyntax: @unchecked Sendable {
    public static let window = 128
    static let maxBlocks = 48

    private let highlighter: IncrementalHighlighter
    private let starts: [Int]
    private let total: Int
    private let lock = NSLock()
    private var cache: [Int: [[ScopedSpan]]] = [:]
    private var order: [Int] = []

    public init?(lines: [String], path: String) {
        guard let lang = SyntaxBridge.languageName(path: path) else { return nil }
        let h = IncrementalHighlighter(lang: lang)
        guard h.isSupported else { return nil }
        var starts: [Int] = []
        starts.reserveCapacity(lines.count)
        var at = 0
        for l in lines {
            starts.append(at)
            at += l.utf16.count + 1
        }
        self.starts = starts
        self.total = max(at - 1, 0)
        h.setText(lines.joined(separator: "\n"))
        self.highlighter = h
    }

    public var isLimited: Bool { highlighter.isLimited }
    public var lineCount: Int { starts.count }

    public func spans(line: Int) -> [ScopedSpan] {
        guard !isLimited, starts.indices.contains(line) else { return [] }
        let block = line / Self.window
        lock.lock()
        defer { lock.unlock() }
        if let hit = cache[block] { return hit[line - block * Self.window] }
        let computed = compute(block: block)
        cache[block] = computed
        order.append(block)
        if order.count > Self.maxBlocks { cache[order.removeFirst()] = nil }
        return computed[line - block * Self.window]
    }

    private func compute(block: Int) -> [[ScopedSpan]] {
        let lo = block * Self.window
        let hi = min(lo + Self.window, starts.count)
        var out = [[ScopedSpan]](repeating: [], count: hi - lo)
        let from = starts[lo]
        let to = hi < starts.count ? starts[hi] - 1 : total
        guard to > from else { return out }
        for s in highlighter.highlight(NSRange(location: from, length: to - from)) {
            var l = max(line(at: s.start), lo)
            while l < hi, starts[l] < s.end {
                let a = max(s.start, starts[l])
                let b = min(s.end, lineEnd(l))
                if a < b { out[l - lo].append(ScopedSpan(a - starts[l], b - starts[l], s.scope)) }
                l += 1
            }
        }
        return out
    }

    private func lineEnd(_ l: Int) -> Int { l + 1 < starts.count ? starts[l + 1] - 1 : total }

    private func line(at offset: Int) -> Int {
        var lo = 0
        var hi = starts.count
        while lo < hi {
            let mid = (lo + hi) / 2
            if starts[mid] <= offset { lo = mid + 1 } else { hi = mid }
        }
        return max(lo - 1, 0)
    }

    public func attributed(line: Int, text: String, palette p: SyntaxPalette) -> AttributedString {
        CodeSyntax.attributed(text, spans: spans(line: line), palette: p)
    }

    public static func color(_ s: SyntaxScope, _ p: SyntaxPalette) -> RGBA {
        switch s {
        case .keyword: p.keyword
        case .string: p.string
        case .number: p.number
        case .comment: p.comment
        case .type: p.type
        case .function: p.function
        case .variable: p.variable
        case .punct: p.punct
        }
    }

    public static func attributed(_ text: String, spans: [ScopedSpan], palette p: SyntaxPalette) -> AttributedString {
        guard !spans.isEmpty, !text.isEmpty else { return AttributedString(text) }
        let u = text.utf16
        var out = AttributedString()
        var pos = 0
        func slice(_ a: Int, _ b: Int) -> String {
            let i = String.Index(utf16Offset: a, in: text)
            let j = String.Index(utf16Offset: b, in: text)
            return String(text[i..<j])
        }
        for s in spans where s.start >= pos && s.end <= u.count && s.start < s.end {
            if s.start > pos { out += AttributedString(slice(pos, s.start)) }
            var seg = AttributedString(slice(s.start, s.end))
            seg.foregroundColor = color(s.scope, p).color
            out += seg
            pos = s.end
        }
        if pos < u.count { out += AttributedString(slice(pos, u.count)) }
        return out
    }
}

extension CodeSyntax: Equatable {
    public static func == (a: CodeSyntax, b: CodeSyntax) -> Bool { a === b }
}
