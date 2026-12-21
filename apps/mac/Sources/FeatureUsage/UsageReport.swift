import Foundation
import Observation
import OrreryBridge

public enum UsagePeriod: String, Sendable, CaseIterable {
    case today, week, month, all

    public var days: Int? {
        switch self {
        case .today: 1
        case .week: 7
        case .month: 30
        case .all: nil
        }
    }
}

public enum UsageMetric: String, Sendable, CaseIterable {
    case tokens, cost
}

public struct UsageQuery: Sendable, Equatable {
    public var period: UsagePeriod = .today
    public var metric: UsageMetric = .tokens
    public var hidden: [String] = ["cacheRead"]
    public var project: String?
    public var model: String?
    public var selectedDay: String?

    public init(period: UsagePeriod = .today) {
        self.period = period
    }
}

public enum QuotaLevel: Sendable, Equatable {
    case ok, warn, critical

    public static func of(_ pct: Double) -> QuotaLevel {
        pct >= 90 ? .critical : pct >= 70 ? .warn : .ok
    }
}

public struct QuotaWindowRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var usedPct: Double
    public var level: QuotaLevel
    public var resetsIn: String?
    public var resetsAt: String?
    public var fullIn: String?
    public var fullBeforeReset: Bool
}

public struct QuotaCardData: Sendable, Equatable, Identifiable {
    public var id: String { provider.rawValue }
    public var provider: Provider
    public var plan: String?
    public var updated: String?
    public var stale = false
    public var windows: [QuotaWindowRow]
}

public struct UsageRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var path: String?
    public var messages: Int
    public var input: Int
    public var output: Int
    public var cacheRead: Int
    public var cacheWrite: Int
    public var cost: Double?
    public var tokens: Int { input + output + cacheRead + cacheWrite }
}

public struct UsageReport: Sendable, Equatable {
    public var quotas: [QuotaCardData]
    public var projects: [UsageRow]
    public var models: [UsageRow]
    public var total: UsageRow
    public var scan: UsageScan?
    public var hasUsage: Bool
    public var costs: UsageCosts?
    public var detail: CoreUsageDetail?
    public var heroTotal: Double = 0
    public var startDay: String?
    public var selectedDay: String?

    public static func build(limits: PlanLimits?, codexLimits: PlanLimits?, usage: UsageSnapshot?, cwds: [String], period: UsagePeriod, now: Date = Date()) -> UsageReport {
        let quotas = [quota(.claude, limits, now: now), quota(.codex, codexLimits, now: now)]
        let buckets = filter(usage?.buckets ?? [], period: period, now: now)
        let roots = usage?.roots ?? [:]
        var known: [String: String] = [:]
        for cwd in cwds { known[UsageSnapshot.projectKey(cwd)] = cwd }
        let projects = rows(buckets, group: { roots[$0.project] ?? $0.project }) { key in
            let path = known[key]
            return (path.flatMap { Format.lastPathComponent($0) } ?? key, path)
        }
        let models = rows(buckets, group: \.model) { (Format.shortModel($0) ?? $0, nil) }
        let total = sum(buckets, id: "total", name: "total", path: nil)
        return UsageReport(quotas: quotas, projects: projects, models: models, total: total, scan: usage?.scan, hasUsage: usage != nil)
    }

    static func quota(_ provider: Provider, _ l: PlanLimits?, now: Date) -> QuotaCardData {
        let windows: [(String, LimitWindow?)] = [("fiveHour", l?.fiveHour), ("sevenDay", l?.sevenDay)]
        let rows = windows.compactMap { id, w -> QuotaWindowRow? in
            guard let w else { return nil }
            let reset = Format.date(w.resetsAt).map { $0.timeIntervalSince(now) }
            let full = w.forecast.flatMap { Format.date($0.fullAt) }.map { $0.timeIntervalSince(now) }
            return QuotaWindowRow(
                id: id, usedPct: min(max(w.usedPct, 0), 100), level: .of(w.usedPct),
                resetsIn: reset.flatMap { $0 > 0 ? Format.duration($0) : nil }, resetsAt: w.resetsAt,
                fullIn: full.flatMap { $0 > 0 ? Format.duration($0) : nil }, fullBeforeReset: w.forecast?.beforeReset ?? false
            )
        }
        let updated = l?.updatedAt.map { Format.age($0, now: now) }.flatMap { $0.isEmpty ? nil : $0 }
        return QuotaCardData(provider: provider, plan: l?.plan, updated: updated, stale: UsageMath.limitsStale(updatedAt: l?.updatedAt, now: now), windows: rows)
    }

    static func filter(_ buckets: [UsageBucket], period: UsagePeriod, now: Date) -> [UsageBucket] {
        guard let days = period.days else { return buckets }
        let cal = Calendar.current
        let start = cal.date(byAdding: .day, value: -(days - 1), to: cal.startOfDay(for: now)) ?? now
        let first = DateFormatter.usageDay.string(from: start)
        return buckets.filter { $0.day >= first }
    }

    static func rows(_ buckets: [UsageBucket], group: (UsageBucket) -> String, label: (String) -> (String, String?)) -> [UsageRow] {
        Dictionary(grouping: buckets, by: group)
            .map { k, list in
                let (name, path) = label(k)
                return sum(list, id: k, name: name, path: path)
            }
            .sorted { $0.tokens != $1.tokens ? $0.tokens > $1.tokens : $0.id < $1.id }
    }

    static func sum(_ list: [UsageBucket], id: String, name: String, path: String?) -> UsageRow {
        var r = UsageRow(id: id, name: name, path: path, messages: 0, input: 0, output: 0, cacheRead: 0, cacheWrite: 0)
        for b in list {
            r.messages += b.messages
            r.input += b.input
            r.output += b.output
            r.cacheRead += b.cacheRead
            r.cacheWrite += b.cacheWrite
        }
        return r
    }
}

@MainActor
@Observable
public final class UsageModel {
    public static let periodKey = "ccm.mac.usage.period.v1"
    public static let metricKey = "ccm.mac.usage.metric.v1"
    public var period: UsagePeriod { didSet { defaults.set(period.rawValue, forKey: Self.periodKey); selectedDay = nil; rebuild() } }
    public var metric: UsageMetric { didSet { defaults.set(metric.rawValue, forKey: Self.metricKey) } }
    public var hidden: [String] = ["cacheRead"]
    public var project: String?
    public var model: String?
    public var selectedDay: String?
    public var columns: UsageColumnWidths { didSet { if columns != oldValue { defaults.set(columns.encoded(), forKey: UsageColumnWidths.storageKey) } } }
    public private(set) var report = UsageReport(quotas: [], projects: [], models: [], total: UsageRow(id: "total", name: "total", path: nil, messages: 0, input: 0, output: 0, cacheRead: 0, cacheWrite: 0), scan: nil, hasUsage: false)
    @ObservationIgnored private var input: (PlanLimits?, PlanLimits?, UsageSnapshot?, [String], CoreUsage?) = (nil, nil, nil, [], nil)
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored public var clock: () -> Date = { Date() }

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        period = UsagePeriod(rawValue: defaults.string(forKey: Self.periodKey) ?? "") ?? .today
        metric = UsageMetric(rawValue: defaults.string(forKey: Self.metricKey) ?? "") ?? .tokens
        columns = UsageColumnWidths.decode(defaults.data(forKey: UsageColumnWidths.storageKey))
    }

    public var query: UsageQuery {
        var q = UsageQuery()
        q.period = period
        q.metric = metric
        q.hidden = hidden
        q.project = project
        q.model = model
        q.selectedDay = selectedDay
        return q
    }

    public func toggleSeries(_ key: String) {
        hidden = UsageMath.toggleSeries(hidden: hidden, key: key)
    }

    public func pickDay(_ day: String?) {
        guard let start = report.startDay else { return }
        selectedDay = UsageMath.selectDay(current: selectedDay, day: day, start: start, today: report.detail?.daily.last?.day ?? start)
    }

    public func clearFilters() {
        project = nil
        model = nil
        selectedDay = nil
    }

    public func update(limits: PlanLimits?, codexLimits: PlanLimits?, usage: UsageSnapshot?, cwds: [String], core: CoreUsage? = nil) {
        input = (limits, codexLimits, usage, cwds, core)
        rebuild()
    }

    private func rebuild() {
        let next = UsageReport.build(limits: input.0, codexLimits: input.1, usage: input.2, cwds: input.3, period: period, now: clock()).applying(core: input.4, cwds: input.3)
        if next != report { report = next }
    }
}
