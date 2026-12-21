import OrreryBridge

enum TermAnchorResult: Equatable {
    case at(Int)
    case drifted
}

struct TermAnchorTools: Sendable {
    var hash: @Sendable (String) -> UInt64
    var relocate: @Sendable (UInt64, Int, Int, [UInt64]) -> Int?

    static let live = TermAnchorTools(
        hash: { TermAnchorBridge.hash(TermAnchor.normalize($0)) },
        relocate: { TermAnchorBridge.relocate(hash: $0, old: $1, firstAbs: $2, hashes: $3) }
    )
}

enum TermAnchor {
    static let radius = TermAnchorBridge.radius

    static func normalize(_ text: String) -> String {
        text.contains("\t") ? text.replacingOccurrences(of: "\t", with: " ") : text
    }

    static func window(around abs: Int) -> Range<Int> {
        max(abs - radius, 0)..<(abs + radius + 1)
    }

    static func resolve(hash: UInt64, abs: Int, text: (Int) -> String?, tools: TermAnchorTools = .live) -> TermAnchorResult {
        guard hash != 0 else { return .at(abs) }
        if let t = text(abs), tools.hash(t) == hash { return .at(abs) }
        let range = window(around: abs)
        let hashes = range.map { a in text(a).map(tools.hash) ?? 0 }
        guard hashes.contains(where: { $0 != 0 }) else { return .at(abs) }
        guard let found = tools.relocate(hash, abs, range.lowerBound, hashes) else { return .drifted }
        return .at(found)
    }

    static func place(_ mark: TermGutterMark, rows: [Int: String], tools: TermAnchorTools = .live) -> (abs: Int, drifted: Bool) {
        switch resolve(hash: mark.hash, abs: mark.abs, text: { rows[$0] }, tools: tools) {
        case .at(let n): return (n, false)
        case .drifted: return (mark.abs, true)
        }
    }

    static func lines(
        _ items: [(line: Int, hash: UInt64)],
        keepMissed: (Int, UInt64) -> Bool = { _, _ in false },
        rows: (Range<Int>) -> [Int: String],
        tools: TermAnchorTools = .live
    ) -> [Int] {
        let hashed = items.filter { $0.line >= 0 && $0.hash != 0 }
        var near: [Int: String] = [:]
        if let lo = hashed.map(\.line).min(), let hi = hashed.map(\.line).max() {
            near = rows(window(around: lo).lowerBound..<window(around: hi).upperBound)
        }
        return items.compactMap { item in
            guard item.line >= 0 else { return nil }
            guard item.hash != 0 else { return item.line }
            if case .at(let n) = resolve(hash: item.hash, abs: item.line, text: { near[$0] }, tools: tools) { return n }
            return keepMissed(item.line, item.hash) ? item.line : nil
        }
    }
}

struct TermPlacement: Equatable {
    var abs: Int
    var drifted: Bool
}

struct TermAnchorKey: Equatable {
    var revision: Int
    var topAbs: Int
    var rows: Int
    var liveTop: Int
}

struct TermAnchorCache {
    private var key: TermAnchorKey?
    private var value: [TermPlacement?] = []

    mutating func resolve(_ k: TermAnchorKey, compute: () -> [TermPlacement?]) -> [TermPlacement?] {
        if key == k { return value }
        value = compute()
        key = k
        return value
    }

    mutating func invalidate() {
        key = nil
        value = []
    }
}
