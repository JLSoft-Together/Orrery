import XCTest
import OrreryBridge
@testable import FeatureUsage

@MainActor
final class UsageStateTests: XCTestCase {
    private func defaults() -> UserDefaults {
        let d = UserDefaults(suiteName: "usage-state-\(UUID().uuidString)")!
        return d
    }

    private func project(_ id: String, tokens: Int, cost: Double, models: Int = 1, days: Int = 1, last: String = "2026-12-16", unpriced: Int = 0) -> CoreProjectRow {
        CoreProjectRow(
            id: id, folders: 1, drive: "/", tokens: tokens, value: Double(tokens), models: models, activeDays: days, lastDay: last,
            row: CoreUsageRow(id: id, messages: 1, input: tokens, output: 0, cacheRead: 0, cacheWrite: 0, cost: cost), unpriced: unpriced
        )
    }

    func testToggleSeriesKeepsOneVisibleThroughCore() {
        let m = UsageModel(defaults: defaults())
        XCTAssertEqual(m.hidden, ["cacheRead"])
        m.toggleSeries("cacheRead")
        XCTAssertEqual(m.hidden, [])
        m.toggleSeries("input")
        m.toggleSeries("output")
        m.toggleSeries("cacheWrite")
        XCTAssertEqual(m.hidden, ["input", "output", "cacheWrite"])
        m.toggleSeries("cacheRead")
        XCTAssertEqual(m.hidden, ["input", "output", "cacheWrite"])
    }

    func testQueryCarriesFiltersAndPeriodChangeClearsDay() {
        let m = UsageModel(defaults: defaults())
        m.project = "/w/app"
        m.model = "claude-opus-5-5"
        m.selectedDay = "2026-12-15"
        XCTAssertEqual(m.query.project, "/w/app")
        XCTAssertEqual(m.query.selectedDay, "2026-12-15")
        m.period = .month
        XCTAssertNil(m.selectedDay)
        XCTAssertEqual(m.query.period, .month)
        m.clearFilters()
        XCTAssertNil(m.project)
        XCTAssertNil(m.model)
    }

    func testMetricIsPersisted() {
        let d = defaults()
        let m = UsageModel(defaults: d)
        m.metric = .cost
        XCTAssertEqual(UsageModel(defaults: d).metric, .cost)
    }

    func testPickDayTogglesInsideRangeOnly() {
        let m = UsageModel(defaults: defaults())
        var c = CoreUsage(
            startDay: "2026-12-10", selectedDay: nil, heroTotal: 1, dailyAverage: nil, todayCost: 0, todayVolume: 0,
            total: CoreUsageRow(id: "total", messages: 1, input: 1, output: 0, cacheRead: 0, cacheWrite: 0, cost: 0), models: [], projects: []
        )
        c.detail.daily = (10...16).map { CoreUsageDay(day: "2026-12-\($0)", input: 1, output: 0, cacheWrite: 0, cacheRead: 0, total: 1) }
        m.update(limits: nil, codexLimits: nil, usage: UsageSnapshot(buckets: []), cwds: [], core: c)
        m.pickDay("2026-12-12")
        XCTAssertEqual(m.selectedDay, "2026-12-12")
        m.pickDay("2026-12-12")
        XCTAssertNil(m.selectedDay)
        m.pickDay("2026-12-01")
        XCTAssertNil(m.selectedDay)
    }

    func testProjectSortAndFilter() {
        let rows = [project("/w/zeta", tokens: 10, cost: 3), project("/w/alpha", tokens: 30, cost: 1, last: "2026-12-10"), project("/w/mid", tokens: 20, cost: 2, models: 4)]
        XCTAssertEqual(UsageProjectSort.sort(rows, key: .tokens, ascending: false).map(\.id), ["/w/alpha", "/w/mid", "/w/zeta"])
        XCTAssertEqual(UsageProjectSort.sort(rows, key: .name, ascending: true).map(\.id), ["/w/alpha", "/w/mid", "/w/zeta"])
        XCTAssertEqual(UsageProjectSort.sort(rows, key: .cost, ascending: true).map(\.id), ["/w/alpha", "/w/mid", "/w/zeta"])
        XCTAssertEqual(UsageProjectSort.sort(rows, key: .models, ascending: false).first?.id, "/w/mid")
        XCTAssertEqual(UsageProjectSort.sort(rows, key: .last, ascending: true).first?.id, "/w/alpha")
        XCTAssertEqual(UsageProjectSort.filter(rows, search: " MID ").map(\.id), ["/w/mid"])
        XCTAssertEqual(UsageProjectSort.filter(rows, search: "").count, 3)
    }

    func testTextHelpers() {
        XCTAssertEqual(UsageText.day("2026-12-16"), "12-16")
        XCTAssertEqual(UsageText.percent(0.123), "+12%")
        XCTAssertEqual(UsageText.percent(-0.5), "-50%")
        XCTAssertEqual(UsageText.value(1.5, metric: .cost), "$1.50")
        XCTAssertEqual(UsageMath.change(current: 15, previous: 10), 0.5)
        XCTAssertNil(UsageMath.change(current: 15, previous: 0))
    }

    func testStaleQuotaCardHidesNothingButFlagsStale() {
        let old = PlanLimits(fiveHour: LimitWindow(usedPct: 40), updatedAt: "2026-12-10T00:00:00Z")
        let now = Format.date("2026-12-16T00:00:00Z")!
        let r = UsageReport.build(limits: old, codexLimits: nil, usage: nil, cwds: [], period: .today, now: now)
        XCTAssertTrue(r.quotas[0].stale)
        XCTAssertFalse(r.quotas[1].stale)
        let fresh = PlanLimits(fiveHour: LimitWindow(usedPct: 40), updatedAt: "2026-12-15T23:50:00Z")
        XCTAssertFalse(UsageReport.build(limits: fresh, codexLimits: nil, usage: nil, cwds: [], period: .today, now: now).quotas[0].stale)
    }

    func testAppliedReportKeepsDetail() {
        var c = CoreUsage(
            startDay: "2026-12-10", selectedDay: "2026-12-12", heroTotal: 42, dailyAverage: nil, todayCost: 0, todayVolume: 0,
            total: CoreUsageRow(id: "total", messages: 1, input: 1, output: 0, cacheRead: 0, cacheWrite: 0, cost: 0), models: [], projects: []
        )
        c.detail.unpriced = 3
        let r = UsageReport.build(limits: nil, codexLimits: nil, usage: nil, cwds: [], period: .week).applying(core: c, cwds: [])
        XCTAssertEqual(r.heroTotal, 42)
        XCTAssertEqual(r.selectedDay, "2026-12-12")
        XCTAssertEqual(r.detail?.unpriced, 3)
    }
}
