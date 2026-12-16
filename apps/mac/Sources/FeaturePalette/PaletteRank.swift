import Foundation
import OrreryBridge

public enum PaletteRank {
    public static let groupCap = 5
    public static let fileLimit = 50
    public static let filesMinQuery = 2

    public struct Hay: Sendable {
        public var label: String
        public var rest: String

        public init(label: String, rest: String = "") {
            self.label = label
            self.rest = rest
        }
    }

    static func words(_ s: String) -> [String] {
        s.split(whereSeparator: { $0.isWhitespace }).map(String.init)
    }

    static func wordStart(_ hay: String, _ w: String) -> Bool {
        var prevAlnum = false
        var idx = hay.startIndex
        while idx < hay.endIndex {
            let ch = hay[idx]
            if !prevAlnum, hay[idx...].hasPrefix(w) { return true }
            prevAlnum = ch.isLetter || ch.isNumber
            idx = hay.index(after: idx)
        }
        return false
    }

    static func run(_ items: [Hay], _ ws: [String], exact: Bool) -> [Int] {
        let norm: (String) -> String = { exact ? $0.lowercased() : TextSearch.fold($0) }
        var scored: [(Int, Int)] = []
        for (i, h) in items.enumerated() {
            let l = norm(h.label)
            let field = norm(h.rest.isEmpty ? h.label : h.label + " " + h.rest)
            guard ws.allSatisfy({ field.contains($0) }) else { continue }
            let score = ws.map { wordStart(l, $0) ? 0 : (l.contains($0) ? 1 : 2) }.max() ?? 0
            scored.append((i, score))
        }
        return scored.enumerated().sorted { ($0.element.1, $0.offset) < ($1.element.1, $1.offset) }.map(\.element.0)
    }

    public static func rank(_ query: String, _ items: [Hay]) -> [Int] {
        let lower = query.lowercased()
        let raw = words(lower)
        if raw.isEmpty { return Array(items.indices) }
        if TextSearch.fold(query) != lower {
            let exact = run(items, raw, exact: true)
            if !exact.isEmpty { return exact }
        }
        return run(items, words(TextSearch.fold(query)), exact: false)
    }

    public static func matchFiles(_ files: [String], _ query: String, scoped: Bool) -> (hits: [Int], cut: Bool) {
        let q = TextSearch.fold(query.trimmingCharacters(in: .whitespaces))
        if !scoped, q.utf16.count < filesMinQuery { return ([], false) }
        var scored: [(Int, Int, Int)] = []
        for (i, path) in files.enumerated() {
            if q.isEmpty { scored.append((i, 0, 0)); continue }
            let p = TextSearch.fold(path)
            let base = p.split(separator: "/").last.map(String.init) ?? p
            let tier: Int
            if base.hasPrefix(q) { tier = 0 }
            else if base.contains(q) { tier = 1 }
            else if p.contains(q) { tier = 2 }
            else if subsequence(q, in: base) { tier = 3 }
            else if subsequence(q, in: p) { tier = 4 }
            else { continue }
            scored.append((i, tier, p.count))
        }
        let sorted = scored.sorted { ($0.1, $0.2, $0.0) < ($1.1, $1.2, $1.0) }
        return (sorted.prefix(fileLimit).map(\.0), sorted.count > fileLimit)
    }

    static func subsequence(_ q: String, in hay: String) -> Bool {
        var it = hay.makeIterator()
        for c in q where !c.isWhitespace {
            var found = false
            while let h = it.next() { if h == c { found = true; break } }
            if !found { return false }
        }
        return true
    }

    public enum Capped: Equatable, Sendable {
        case item(Int)
        case more(PaletteKind, Int)
    }

    public static func cap(_ visible: [Int], section: (Int) -> PaletteKind, limit: Int = groupCap) -> [Capped] {
        var order: [PaletteKind] = []
        for ix in visible where !order.contains(section(ix)) { order.append(section(ix)) }
        var out: [Capped] = []
        for s in order {
            let members = visible.filter { section($0) == s }
            out += members.prefix(limit).map { .item($0) }
            if members.count > limit { out.append(.more(s, members.count - limit)) }
        }
        return out
    }
}
