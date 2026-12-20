import Foundation
import OrreryBridge

public struct HistorySession: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var project: String
    public var status: SessionStatus
    public var startedAt: String?
    public var endedAt: String?

    public init(id: String, title: String, project: String, status: SessionStatus, startedAt: String?, endedAt: String?) {
        self.id = id
        self.title = title
        self.project = project
        self.status = status
        self.startedAt = startedAt
        self.endedAt = endedAt
    }
}

public struct HistorySpan: Sendable, Equatable {
    public var tool: String
    public var start: String
    public var outcome: ToolOutcome?

    public init(tool: String, start: String, outcome: ToolOutcome?) {
        self.tool = tool
        self.start = start
        self.outcome = outcome
    }
}

public struct HistoryRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var project: String
    public var status: SessionStatus
    public var started: Date?
    public var minutes: Int?
    public var live: Bool
    public var cwd: String?
    public var sessionId: String?
    public var model: String? = nil
    public var provider: Provider? = nil
}

public struct ToolStat: Sendable, Equatable, Identifiable {
    public var tool: String
    public var calls: Int
    public var errors: Int
    public var errorRate: Double?
    public var bar: Double?
    public var id: String { tool }
}

public struct HeatGrid: Sendable, Equatable {
    public var rows: [[Int]] = Array(repeating: Array(repeating: 0, count: 24), count: 7)
    public var max = 0
    public var total = 0
    public var peak: (weekday: Int, hour: Int)?

    public static func == (a: HeatGrid, b: HeatGrid) -> Bool {
        a.rows == b.rows && a.max == b.max && a.total == b.total && a.peak?.weekday == b.peak?.weekday && a.peak?.hour == b.peak?.hour
    }

    public mutating func add(weekday: Int, hour: Int, count: Int = 1) {
        guard (0...6).contains(weekday), (0...23).contains(hour), count > 0 else { return }
        rows[weekday][hour] += count
        total += count
    }

    mutating func finish() {
        max = 0
        peak = nil
        for (d, row) in rows.enumerated() {
            for (h, n) in row.enumerated() where n > max {
                max = n
                peak = (d, h)
            }
        }
    }

    public static func level(_ n: Int, max: Int) -> Int {
        guard n > 0, max > 0 else { return 0 }
        return min((n * 4 + max - 1) / max, 4)
    }

    public static func build(_ dates: [Date], timeZone: TimeZone) -> HeatGrid {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = timeZone
        var g = HeatGrid()
        for d in dates {
            let c = cal.dateComponents([.weekday, .hour], from: d)
            guard let w = c.weekday, let h = c.hour else { continue }
            g.add(weekday: (w + 5) % 7, hour: h)
        }
        g.finish()
        return g
    }
}

public struct HistoryData: Sendable, Equatable {
    public var sessions: [HistoryRow] = []
    public var all: [HistoryRow] = []
    public var coreHeat = false
    public var coreTools = false
    public var heat = HeatGrid()
    public var tools: [ToolStat] = []
    public var totalSessions = 0
    public var totalMinutes = 0
    public var totalCalls = 0

    public static let recentMax = 60

    public static func derive(sessions: [HistorySession], spans: [HistorySpan], now: Date, timeZone: TimeZone) -> HistoryData {
        var rows: [HistoryRow] = sessions.map { s in
            let started = Format.date(s.startedAt)
            let end = Format.date(s.endedAt) ?? now
            return HistoryRow(
                id: s.id, title: s.title, project: s.project, status: s.status, started: started,
                minutes: started.map { max(Int(end.timeIntervalSince($0)), 0) / 60 }, live: s.endedAt == nil
            )
        }
        rows.sort { a, b in
            switch (a.started, b.started) {
            case let (x?, y?) where x != y: return x > y
            case (nil, _?): return false
            case (_?, nil): return true
            default: return a.id < b.id
            }
        }
        let totalMinutes = rows.compactMap(\.minutes).reduce(0, +)
        let totalSessions = rows.count
        let recent = Array(rows.prefix(recentMax))
        var stamps = spans.compactMap { Format.date($0.start) }
        stamps += sessions.compactMap { Format.date($0.startedAt) }
        var byTool: [String: (calls: Int, errors: Int)] = [:]
        for s in spans where !s.tool.isEmpty {
            var e = byTool[s.tool] ?? (0, 0)
            e.calls += 1
            if s.outcome == .error { e.errors += 1 }
            byTool[s.tool] = e
        }
        let tools = byTool.map { ToolStat(tool: $0.key, calls: $0.value.calls, errors: $0.value.errors) }
            .sorted { $0.calls != $1.calls ? $0.calls > $1.calls : $0.tool < $1.tool }
        return HistoryData(
            sessions: recent, all: rows, heat: HeatGrid.build(stamps, timeZone: timeZone), tools: tools,
            totalSessions: totalSessions, totalMinutes: totalMinutes, totalCalls: tools.reduce(0) { $0 + $1.calls }
        )
    }
}
