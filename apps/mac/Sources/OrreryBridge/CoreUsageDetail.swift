import Foundation
@preconcurrency import OrreryFFI

public struct CoreUsageDay: Sendable, Equatable, Identifiable {
    public let day: String
    public let input: Double
    public let output: Double
    public let cacheWrite: Double
    public let cacheRead: Double
    public let total: Double
    public var id: String { day }

    public init(day: String, input: Double, output: Double, cacheWrite: Double, cacheRead: Double, total: Double) {
        self.day = day
        self.input = input
        self.output = output
        self.cacheWrite = cacheWrite
        self.cacheRead = cacheRead
        self.total = total
    }

    public func value(_ series: String) -> Double {
        switch series {
        case "input": input
        case "output": output
        case "cacheWrite": cacheWrite
        default: cacheRead
        }
    }
}

public struct CoreUsageGroup: Sendable, Equatable, Identifiable {
    public let id: String
    public let value: Double
    public let row: CoreUsageRow
    public let unpriced: Int
    public var tokens: Int { row.input + row.output + row.cacheRead + row.cacheWrite }

    public init(id: String, value: Double, row: CoreUsageRow, unpriced: Int) {
        self.id = id
        self.value = value
        self.row = row
        self.unpriced = unpriced
    }
}

public struct CoreProjectRow: Sendable, Equatable, Identifiable {
    public let id: String
    public let folders: Int
    public let drive: String
    public let tokens: Int
    public let value: Double
    public let models: Int
    public let activeDays: Int
    public let lastDay: String
    public let row: CoreUsageRow
    public let unpriced: Int

    public init(id: String, folders: Int, drive: String, tokens: Int, value: Double, models: Int, activeDays: Int, lastDay: String, row: CoreUsageRow, unpriced: Int) {
        self.id = id
        self.folders = folders
        self.drive = drive
        self.tokens = tokens
        self.value = value
        self.models = models
        self.activeDays = activeDays
        self.lastDay = lastDay
        self.row = row
        self.unpriced = unpriced
    }
}

public struct CoreUsagePrevious: Sendable, Equatable {
    public let from: String
    public let to: String
    public let value: Double
    public let tokens: Int

    public init(from: String, to: String, value: Double, tokens: Int) {
        self.from = from
        self.to = to
        self.value = value
        self.tokens = tokens
    }
}

public struct CoreUsageDetail: Sendable, Equatable {
    public var daily: [CoreUsageDay] = []
    public var visibleSeries: [String] = []
    public var seriesTotals: [String: Double] = [:]
    public var models: [String] = []
    public var projects: [String] = []
    public var modelSlots: [String: Int] = [:]
    public var byModel: [CoreUsageGroup] = []
    public var byProject: [CoreUsageGroup] = []
    public var projectRows: [CoreProjectRow] = []
    public var previous: CoreUsagePrevious?
    public var unpriced = 0

    public init() {}

    init(_ d: UsageViewDto) {
        daily = d.daily.map {
            CoreUsageDay(day: $0.day, input: $0.values.input, output: $0.values.output, cacheWrite: $0.values.cacheWrite, cacheRead: $0.values.cacheRead, total: $0.total)
        }
        visibleSeries = d.visibleSeries
        seriesTotals = ["input": d.seriesTotals.input, "output": d.seriesTotals.output, "cacheWrite": d.seriesTotals.cacheWrite, "cacheRead": d.seriesTotals.cacheRead]
        models = d.models
        projects = d.projects
        modelSlots = d.modelSlots.mapValues { Int($0) }
        byModel = d.byModel.map(Self.group)
        byProject = d.byProject.map(Self.group)
        projectRows = d.projectRows.map {
            CoreProjectRow(
                id: $0.id, folders: Int($0.folders), drive: $0.drive, tokens: Int(clamping: $0.volume), value: $0.value, models: Int($0.models),
                activeDays: Int($0.activeDays), lastDay: $0.lastDay, row: CoreUsageRow(id: $0.id, agg: $0.agg), unpriced: Int(clamping: $0.agg.unpriced)
            )
        }
        previous = d.previous.map { p in
            let a = p.totals
            return CoreUsagePrevious(from: p.from, to: p.to, value: p.value, tokens: Int(clamping: a.input &+ a.output &+ a.cacheWrite &+ a.cacheRead))
        }
        unpriced = Int(clamping: d.totals.unpriced)
    }

    static func group(_ g: GroupRowDto) -> CoreUsageGroup {
        CoreUsageGroup(id: g.id, value: g.value, row: CoreUsageRow(id: g.id, agg: g.agg), unpriced: Int(clamping: g.agg.unpriced))
    }
}

public enum UsageMath {
    public static func change(current: Double, previous: Double) -> Double? {
        OrreryFFI.usageChange(current: current, previous: previous)
    }

    public static func cacheHitRate(input: Double, cacheWrite: Double, cacheRead: Double) -> Double? {
        OrreryFFI.usageCacheHitRate(input: input, cacheWrite: cacheWrite, cacheRead: cacheRead)
    }

    public static func toggleSeries(hidden: [String], key: String) -> [String] {
        OrreryFFI.usageToggleSeries(hidden: hidden, key: key)
    }

    public static func selectDay(current: String?, day: String?, start: String, today: String) -> String? {
        OrreryFFI.usageSelectDay(current: current, day: day, start: start, today: today)
    }

    public static func limitsStale(updatedAt: String?, now: Date = Date()) -> Bool {
        OrreryFFI.usageLimitsStale(updatedAt: updatedAt, nowMs: Int64(now.timeIntervalSince1970 * 1000))
    }
}
