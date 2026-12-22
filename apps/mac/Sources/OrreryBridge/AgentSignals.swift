import Foundation

public enum QuotaForecast {
    public static let windowHours: Double = 5
    public static let minElapsed: TimeInterval = 10 * 60

    public static func fullAt(_ w: LimitWindow, now: Date = Date(), hours: Double = windowHours) -> Date? {
        guard w.usedPct > 0, w.usedPct < 100, let reset = w.resetsAt.flatMap(Format.date), reset > now else { return nil }
        let start = reset.addingTimeInterval(-hours * 3600)
        let elapsed = now.timeIntervalSince(start)
        guard elapsed >= minElapsed else { return nil }
        let rate = w.usedPct / elapsed
        let full = now.addingTimeInterval((100 - w.usedPct) / rate)
        return full < reset ? full : nil
    }
}

public enum LimitReset {
    public static let grace: TimeInterval = 15

    public static func date(_ resetsAt: String?, now: Date) -> Date? {
        guard let at = Format.date(resetsAt), at.addingTimeInterval(grace) > now else { return nil }
        return at
    }
}

public struct ClashFile: Sendable, Equatable, Identifiable {
    public var path: String
    public var others: [String]
    public var id: String { path }
}

public enum ClashFinder {
    public static let maxIgnored = 200

    public static func edits(_ spans: [ToolSpan]) -> Set<String> {
        Set(spans.compactMap { s in s.access == .edit ? s.path : nil })
    }

    public static func find(session: String, state: MonitorState, ignored: Set<String>) -> [ClashFile] {
        guard let me = state.terminals[session], !me.isEnded else { return [] }
        let mine = edits(state.spans.spans(of: session)).subtracting(ignored)
        guard !mine.isEmpty else { return [] }
        var hits: [String: [String]] = [:]
        for t in state.orderedTerminals where t.id != session && !t.isEnded {
            for path in edits(state.spans.spans(of: t.id)).intersection(mine) { hits[path, default: []].append(t.displayName) }
        }
        return hits.map { ClashFile(path: $0.key, others: $0.value.sorted()) }.sorted { $0.path < $1.path }
    }

    public static func ignoreKey(session: String, path: String) -> String { "\(session)|\(path)" }
}
