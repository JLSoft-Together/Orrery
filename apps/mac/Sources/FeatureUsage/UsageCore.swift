import Foundation
import OrreryBridge

public struct UsageCosts: Sendable, Equatable {
    public var total: Double
    public var today: Double
    public var dailyAverage: Double?
}

public enum UsageMoney {
    public static func text(_ value: Double) -> String {
        String(format: "$%.2f", value)
    }
}

extension UsageReport {
    public func applying(core: CoreUsage?, cwds: [String]) -> UsageReport {
        guard let core else { return self }
        var known: [String: String] = [:]
        for cwd in cwds { known[UsageSnapshot.projectKey(cwd)] = cwd }
        var out = self
        out.total = Self.row(core.total, name: "total", path: nil)
        out.projects = core.projects.map { r in
            let path = known[r.id] ?? (r.id.hasPrefix("/") ? r.id : nil)
            return Self.row(r, name: path.flatMap { Format.lastPathComponent($0) } ?? r.id, path: path)
        }
        .sorted { $0.tokens != $1.tokens ? $0.tokens > $1.tokens : $0.id < $1.id }
        out.models = core.models.map { Self.row($0, name: Format.shortModel($0.id) ?? $0.id, path: nil) }
            .sorted { $0.tokens != $1.tokens ? $0.tokens > $1.tokens : $0.id < $1.id }
        out.hasUsage = true
        out.costs = UsageCosts(total: core.total.cost, today: core.todayCost, dailyAverage: core.dailyAverage)
        out.detail = core.detail
        out.heroTotal = core.heroTotal
        out.startDay = core.startDay
        out.selectedDay = core.selectedDay
        return out
    }

    static func row(_ r: CoreUsageRow, name: String, path: String?) -> UsageRow {
        UsageRow(id: r.id, name: name, path: path, messages: r.messages, input: r.input, output: r.output, cacheRead: r.cacheRead, cacheWrite: r.cacheWrite, cost: r.cost)
    }
}
