import Foundation
import OrreryBridge

public struct ProjectMonogram: Sendable, Equatable {
    public static let toneCount: UInt32 = 8

    public var letter: String
    public var tone: Int

    public static func of(_ project: String) -> ProjectMonogram {
        ProjectMonogram(letter: letter(project), tone: tone(project))
    }

    public static func tone(_ key: String) -> Int {
        var h: UInt32 = 0
        for u in key.utf16 { h = h &* 31 &+ UInt32(u) }
        return Int(h % toneCount)
    }

    public static func letter(_ name: String) -> String {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let ch = trimmed.first(where: { $0.isLetter || $0.isNumber }) else { return "?" }
        return String(ch).uppercased()
    }
}

public enum ContextMeterTone: Sendable, Equatable {
    case ok, warn, over
}

public struct ContextMeter: Sendable, Equatable {
    public static let warnAt = 0.8

    public var fraction: Double
    public var tone: ContextMeterTone
    public var now: Int
    public var max: Int

    public var showsLabel: Bool { tone != .ok }

    public static func of(tokens: Double?, window: Double?) -> ContextMeter? {
        guard let tokens, let window, tokens.isFinite, window.isFinite, tokens > 0, window > 0 else { return nil }
        let ratio = tokens / window
        let tone: ContextMeterTone = ratio > 1 ? .over : ratio >= warnAt ? .warn : .ok
        return ContextMeter(fraction: min(ratio, 1), tone: tone, now: Int(tokens.rounded()), max: Int(window.rounded()))
    }

    public static func of(_ card: OrbitCard) -> ContextMeter? {
        if let m = of(tokens: card.contextTokens, window: card.contextWindow) { return m }
        guard let pct = card.contextPct, pct > 0 else { return nil }
        return of(tokens: pct, window: 100)
    }

    public static func compact(_ n: Int) -> String {
        n >= 1_000_000 ? String(format: "%.1fM", Double(n) / 1_000_000) : n >= 1000 ? String(format: "%.0fk", Double(n) / 1000) : String(n)
    }

    public var label: String { "\(Self.compact(now)) / \(Self.compact(max))" }
}

public struct SubagentEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var kind: String
    public var tool: String?
    public var since: String?
    public var status: SessionStatus

    public init(_ a: Agent) {
        id = a.id
        name = a.name ?? a.description ?? a.type ?? a.id
        kind = a.type ?? ""
        tool = a.currentTool
        since = a.currentTool == nil ? a.startedAt : (a.currentToolStartedAt ?? a.startedAt)
        status = a.status
    }

    public var live: Bool { status == .working || status == .waiting }
}

public struct DoneRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var ref: SessionRef
    public var at: Date
    public var time: String
    public var title: String
    public var project: String
    public var files: Int?
}

public struct DoneSplit: Sendable, Equatable {
    public var shown: [DoneRow]
    public var more: Int
}

public enum DoneTimeline {
    public static let visible = 3

    public static func rows(_ cards: [OrbitCard], now: Date, calendar: Calendar = .current) -> [DoneRow] {
        let start = calendar.startOfDay(for: now)
        return cards.compactMap { c -> DoneRow? in
            guard c.bucket == .ended, !c.failed else { return nil }
            guard let at = Format.date(c.endedAt) ?? Format.date(c.activity.isEmpty ? nil : c.activity), at >= start else { return nil }
            let files = (c.diff?.files ?? 0) > 0 ? c.diff?.files : nil
            return DoneRow(id: c.id, ref: c.ref, at: at, time: Format.clock(at), title: c.title, project: c.project, files: files)
        }
        .sorted { $0.at != $1.at ? $0.at > $1.at : $0.id < $1.id }
    }

    public static func split(_ rows: [DoneRow], expanded: Bool, limit: Int = visible) -> DoneSplit {
        if expanded || rows.count <= limit { return DoneSplit(shown: rows, more: 0) }
        return DoneSplit(shown: Array(rows.prefix(limit)), more: rows.count - limit)
    }
}

public enum ExternalOwner {
    public static func find(from pid: Int, parent: (Int) -> Int?, isApp: (Int) -> Bool, maxDepth: Int = 16) -> Int? {
        var cur = pid
        var seen = Set<Int>()
        for _ in 0..<maxDepth {
            guard cur > 1, seen.insert(cur).inserted else { return nil }
            if isApp(cur) { return cur }
            guard let next = parent(cur) else { return nil }
            cur = next
        }
        return nil
    }
}
