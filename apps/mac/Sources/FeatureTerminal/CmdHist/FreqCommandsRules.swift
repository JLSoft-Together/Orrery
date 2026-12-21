import Foundation

public struct FreqPrefs: Equatable, Sendable, Codable {
    public var pins: [String] = []
    public var hidden: [String] = []

    public init(pins: [String] = [], hidden: [String] = []) {
        self.pins = pins
        self.hidden = hidden
    }

    public var isEmpty: Bool { pins.isEmpty && hidden.isEmpty }
}

public struct FreqChip: Equatable, Identifiable, Sendable {
    public let cmd: String
    public let count: Int
    public let pinned: Bool
    public var id: String { cmd }
}

public enum FreqRules {
    public static let shownMax = 8
    public static let minCount = 2
    public static let cmdMax = 200
    public static let pinsMax = 10
    public static let hiddenMax = 50
    public static let projectsMax = 40
    public static let storeKey = "ccm.freqCmds.v2"
    public static let legacyKey = "ccm.freqCmds"
    static let trivial: Set<String> = ["cd", "ls", "dir", "clear", "cls", "exit", "pwd", "ll", "history"]
    static let secretWords = try? NSRegularExpression(pattern: "token|secret|passw(?:or)?d|passwd|api[_-]?key|apikey|bearer|credential|private[_-]?key|authorization", options: .caseInsensitive)
    static let sensitiveAssign = try? NSRegularExpression(pattern: "\\b[A-Za-z0-9_]*(?:key|token|secret|pass|pwd|auth)[A-Za-z0-9_]*\\s*=", options: .caseInsensitive)

    public static func isSecret(_ cmd: String, mask: (String) -> String) -> Bool {
        let range = NSRange(cmd.startIndex..., in: cmd)
        if secretWords?.firstMatch(in: cmd, range: range) != nil || sensitiveAssign?.firstMatch(in: cmd, range: range) != nil { return true }
        return mask(cmd) != cmd
    }

    public static func isChip(_ raw: String, mask: (String) -> String) -> Bool {
        let cmd = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cmd.isEmpty, cmd.count <= cmdMax, !cmd.contains(where: \.isNewline) else { return false }
        let words = cmd.split(whereSeparator: \.isWhitespace)
        if let first = words.first, trivial.contains(String(first)), words.count <= 2 { return false }
        return !isSecret(cmd, mask: mask)
    }

    static func capped(_ list: [String], max: Int) -> [String] {
        var out: [String] = []
        for s in list where !s.isEmpty && !out.contains(s) { out.append(s) }
        return Array(out.suffix(max))
    }

    public static func sanitize(_ p: FreqPrefs, mask: (String) -> String) -> FreqPrefs {
        FreqPrefs(pins: capped(p.pins.filter { isChip($0, mask: mask) }, max: pinsMax), hidden: capped(p.hidden, max: hiddenMax))
    }

    public static func togglePin(_ p: FreqPrefs, _ cmd: String, mask: (String) -> String) -> FreqPrefs {
        let pins = p.pins.contains(cmd) ? p.pins.filter { $0 != cmd } : p.pins + [cmd]
        return sanitize(FreqPrefs(pins: pins, hidden: p.hidden.filter { $0 != cmd }), mask: mask)
    }

    public static func hide(_ p: FreqPrefs, _ cmd: String, mask: (String) -> String) -> FreqPrefs {
        sanitize(FreqPrefs(pins: p.pins.filter { $0 != cmd }, hidden: p.hidden + [cmd]), mask: mask)
    }

    public static func clearHidden(_ p: FreqPrefs) -> FreqPrefs {
        FreqPrefs(pins: p.pins, hidden: [])
    }

    public static func count(_ items: [CmdHistEntry], mask: (String) -> String) -> [String: (count: Int, last: UInt64)] {
        var map: [String: (count: Int, last: UInt64)] = [:]
        for e in items {
            let cmd = e.cmd.trimmingCharacters(in: .whitespacesAndNewlines)
            guard isChip(cmd, mask: mask) else { continue }
            if let cur = map[cmd] { map[cmd] = (cur.count + 1, max(cur.last, e.at)) } else { map[cmd] = (1, e.at) }
        }
        return map
    }

    public static func rank(_ items: [CmdHistEntry], prefs: FreqPrefs, mask: (String) -> String, limit: Int = shownMax) -> [FreqChip] {
        let counts = count(items, mask: mask)
        let hidden = Set(prefs.hidden)
        let pinned = prefs.pins.filter { isChip($0, mask: mask) && !hidden.contains($0) }.map { FreqChip(cmd: $0, count: counts[$0]?.count ?? 0, pinned: true) }
        let pinSet = Set(pinned.map(\.cmd))
        let rest = counts
            .filter { $0.value.count >= minCount && !hidden.contains($0.key) && !pinSet.contains($0.key) }
            .sorted { a, b in
                if a.value.count != b.value.count { return a.value.count > b.value.count }
                if a.value.last != b.value.last { return a.value.last > b.value.last }
                return a.key < b.key
            }
            .map { FreqChip(cmd: $0.key, count: $0.value.count, pinned: false) }
        return Array((pinned + rest).prefix(max(limit, pinned.count)))
    }

    public static func parseStore(_ raw: String?, mask: (String) -> String) -> [String: FreqPrefs] {
        guard let raw, let data = raw.data(using: .utf8), let dict = try? JSONDecoder().decode([String: FreqPrefs].self, from: data) else { return [:] }
        var out: [String: FreqPrefs] = [:]
        for (k, p) in dict.sorted(by: { $0.key < $1.key }).suffix(projectsMax) { out[k] = sanitize(p, mask: mask) }
        return out
    }

    public static func encode(_ store: [String: FreqPrefs], project: String, prefs: FreqPrefs, mask: (String) -> String) -> String? {
        var next = store
        next[project] = nil
        let clean = sanitize(prefs, mask: mask)
        if !clean.isEmpty { next[project] = clean }
        if next.count > projectsMax {
            for k in next.keys.sorted().prefix(next.count - projectsMax) where k != project { next[k] = nil }
        }
        let enc = JSONEncoder()
        enc.outputFormatting = [.sortedKeys]
        guard let data = try? enc.encode(next) else { return nil }
        return String(data: data, encoding: .utf8)
    }
}
