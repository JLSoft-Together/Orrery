import Foundation
@preconcurrency import OrreryFFI

public struct CoreHeatGrid: Sendable, Equatable, Decodable {
    public struct Peak: Sendable, Equatable, Decodable {
        public let weekday: Int
        public let hour: Int
    }

    public let rows: [[Double]]
    public let max: Double
    public let total: Double
    public let peak: Peak?
}

public struct CoreToolRow: Sendable, Equatable, Decodable, Identifiable {
    public let name: String
    public let n: Int
    public let errors: Int?
    public let errorRate: Double?
    public let bar: Double
    public var id: String { name }
}

public struct CoreToolStats: Sendable, Equatable, Decodable {
    public let days: Int
    public let totalCalls: Int
    public let tools: [CoreToolRow]
    public let skills: [CoreToolRow]
    public let agents: [CoreToolRow]
    public let mcp: [CoreToolRow]
}

public struct CoreUnusedItem: Sendable, Equatable, Decodable, Identifiable {
    public let kind: String
    public let name: String
    public let scope: String
    public var id: String { kind + ":" + name + ":" + scope }
}

public struct CoreResumeState: Sendable, Equatable, Decodable {
    public let reason: String?
    public let action: String?
}

public struct CoreRecapRow: Sendable, Equatable, Decodable, Identifiable {
    public let id: String
    public let tokens: Int
    public let cost: Double
}

public struct CoreRecapDay: Sendable, Equatable, Decodable {
    public let day: String
    public let tokens: Int
    public let cost: Double
}

public struct CoreRecapTokens: Sendable, Equatable, Decodable {
    public let input: Int
    public let output: Int
    public let cacheWrite: Int
    public let cacheRead: Int
    public let messages: Int

    public var shown: Int { input + output + cacheWrite }
}

public struct CoreRecapEnded: Sendable, Equatable, Decodable, Identifiable {
    public let id: String
    public let title: String
    public let startedAt: String?
    public let endedAt: String
    public let inputTokens: Int
    public let outputTokens: Int
}

public struct CoreLaneTime: Sendable, Equatable, Decodable {
    public let working: Double
    public let waiting: Double
    public let idle: Double
}

public struct CoreRecap: Sendable, Equatable, Decodable {
    public let day: String
    public let days: [String]
    public let perDay: [CoreRecapDay]
    public let tokens: CoreRecapTokens
    public let cost: Double
    public let models: [CoreRecapRow]
    public let projects: [CoreRecapRow]
    public let ended: [CoreRecapEnded]
    public let time: CoreLaneTime?
    public let sessionsSeen: Int?
}

public struct CorePeriodTotals: Sendable, Equatable, Decodable {
    public let cost: Double
    public let tokens: Int
}

public struct CoreRecapResult: Sendable, Equatable, Decodable {
    public let recap: CoreRecap
    public let previous: CorePeriodTotals?
}

public enum HistoryCore {
    static func decode<T: Decodable>(_ type: T.Type, _ text: String) -> T? {
        try? JSONDecoder().decode(type, from: Data(text.utf8))
    }

    public static func heatGrid(_ heatmapJSON: String?) -> CoreHeatGrid? {
        (try? OrreryFFI.historyHeatGrid(heatmapJson: heatmapJSON)).flatMap { decode(CoreHeatGrid.self, $0) }
    }

    public static func heatLevel(_ n: Double, max: Double) -> Int {
        Int(OrreryFFI.historyHeatLevel(n: n, max: max))
    }

    public static func toolStats(_ json: String) -> CoreToolStats? {
        (try? OrreryFFI.historyToolStats(statsJson: json)).flatMap { decode(CoreToolStats.self, $0) }
    }

    public static func unusedItems(status: String, stats: String) -> [CoreUnusedItem] {
        (try? OrreryFFI.historyUnusedItems(statusJson: status, statsJson: stats)).flatMap { decode([CoreUnusedItem].self, $0) } ?? []
    }

    public static func resumeState(hasTerminals: Bool, sessionId: String?, cwd: String?, runningElsewhere: Bool, hasOpenPane: Bool, paneKey: String?) -> CoreResumeState? {
        var o: [String: Any] = ["hasTerminals": hasTerminals, "runningElsewhere": runningElsewhere, "hasOpenPane": hasOpenPane]
        if let sessionId { o["sessionId"] = sessionId }
        if let cwd { o["cwd"] = cwd }
        if let paneKey { o["paneKey"] = paneKey }
        guard let data = try? JSONSerialization.data(withJSONObject: o), let text = String(data: data, encoding: .utf8) else { return nil }
        return (try? OrreryFFI.historyResumeState(inputJson: text)).flatMap { decode(CoreResumeState.self, $0) }
    }

    public static func filterSessions(rows: [[String: String]], query: String) -> [Int] {
        guard let data = try? JSONSerialization.data(withJSONObject: rows), let text = String(data: data, encoding: .utf8) else { return Array(rows.indices) }
        return ((try? OrreryFFI.historyFilterSessions(rowsJson: text, query: query)) ?? []).map(Int.init)
    }

    public static func recap(_ inputJSON: String) -> CoreRecapResult? {
        (try? OrreryFFI.recapBuild(inputJson: inputJSON)).flatMap { decode(CoreRecapResult.self, $0) }
    }

    public static func recapCSV(_ inputJSON: String) -> String? {
        try? OrreryFFI.recapCsvText(inputJson: inputJSON)
    }
}

public enum SaveFile {
    @MainActor
    public static func path(name: String) -> String? {
        MacDialogs.saveAs(SaveAsDto(title: nil, start: nil, name: name, filters: []))
    }
}
