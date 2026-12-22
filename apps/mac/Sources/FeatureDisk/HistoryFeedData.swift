import Foundation
import OrreryBridge

struct FeedRecord: Decodable {
    var id: String
    var title: String
    var cwd: String?
    var sessionId: String?
    var model: String?
    var provider: String?
    var startedAt: String?
    var endedAt: String
}

extension HistoryData {
    public static func derive(sessions: [HistorySession], spans: [HistorySpan], feed: HistoryFeed, now: Date, timeZone: TimeZone) -> HistoryData {
        var d = derive(sessions: sessions, spans: spans, now: now, timeZone: timeZone)
        guard !feed.isEmpty else { return d }
        if feed.loaded {
            let live = Set(d.all.map(\.id))
            let ended = feed.sessions.compactMap { text in
                try? JSONDecoder().decode(FeedRecord.self, from: Data(text.utf8))
            }
            .filter { !live.contains($0.id) }
            .map { r -> HistoryRow in
                let started = Format.date(r.startedAt)
                let end = Format.date(r.endedAt)
                let minutes: Int? = started.flatMap { s in end.map { max(Int($0.timeIntervalSince(s)), 0) / 60 } }
                return HistoryRow(
                    id: r.id, title: r.title, project: Format.lastPathComponent(r.cwd ?? "") ?? "", status: .done, started: started ?? end,
                    minutes: minutes, live: false, cwd: r.cwd, sessionId: r.sessionId, model: r.model, provider: r.provider.map { Provider(rawValue: $0) ?? .unknown }
                )
            }
            var rows = d.all + ended
            rows.sort { a, b in
                switch (a.started, b.started) {
                case let (x?, y?) where x != y: return x > y
                case (nil, _?): return false
                case (_?, nil): return true
                default: return a.id < b.id
                }
            }
            d.all = rows
            d.sessions = Array(rows.prefix(recentMax))
            d.totalSessions = rows.count
            d.totalMinutes = rows.compactMap(\.minutes).reduce(0, +)
        }
        if let json = feed.heatmap, let g = HistoryCore.heatGrid(json) {
            d.heat = HeatGrid(core: g)
            d.coreHeat = true
        }
        if let json = feed.toolStats, let s = HistoryCore.toolStats(json) {
            d.tools = s.tools.map { ToolStat(tool: $0.name, calls: $0.n, errors: $0.errors ?? 0, errorRate: $0.errorRate, bar: $0.bar) }
            d.totalCalls = s.totalCalls
            d.coreTools = true
        }
        return d
    }
}

extension HeatGrid {
    init(core: CoreHeatGrid) {
        self.init()
        rows = core.rows.map { $0.map { Int($0.rounded()) } }
        max = Int(core.max.rounded())
        total = Int(core.total.rounded())
        peak = core.peak.map { ($0.weekday, $0.hour) }
    }
}

public enum HistoryResume {
    public static func reasonKey(_ r: CoreResumeState?) -> String? {
        r?.reason.map { "history.resume.\($0)" }
    }

    public static func state(for row: HistoryRow, hasTerminals: Bool, runningElsewhere: Bool = false, hasOpenPane: Bool = false) -> CoreResumeState? {
        HistoryCore.resumeState(
            hasTerminals: hasTerminals, sessionId: row.sessionId ?? row.id, cwd: row.cwd, runningElsewhere: runningElsewhere || row.live, hasOpenPane: hasOpenPane, paneKey: nil
        )
    }
}
