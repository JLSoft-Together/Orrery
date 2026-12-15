import XCTest
import OrreryBridge
@testable import FeatureUsage

final class UsageCoreTests: XCTestCase {
    func core() -> CoreUsage {
        CoreUsage(
            startDay: "2026-12-16", selectedDay: nil, heroTotal: 3.5, dailyAverage: 1.25, todayCost: 0.75,
            todayVolume: 10,
            total: CoreUsageRow(id: "total", messages: 9, input: 100, output: 50, cacheRead: 400, cacheWrite: 10, cost: 3.5),
            models: [
                CoreUsageRow(id: "claude-sonnet-5", messages: 2, input: 1, output: 1, cacheRead: 0, cacheWrite: 0, cost: 0.1),
                CoreUsageRow(id: "claude-opus-5-5", messages: 7, input: 99, output: 49, cacheRead: 400, cacheWrite: 10, cost: 3.4),
            ],
            projects: [CoreUsageRow(id: "/Users/dev/work/orrery", messages: 9, input: 100, output: 50, cacheRead: 400, cacheWrite: 10, cost: 3.5)]
        )
    }

    func testNilCoreKeepsLocalReport() {
        let r = UsageReport.build(limits: nil, codexLimits: nil, usage: nil, cwds: [], period: .today)
        XCTAssertEqual(r.applying(core: nil, cwds: []), r)
    }

    func testCoreReplacesTotalsAndRows() {
        let local = UsageReport.build(limits: PlanLimits(fiveHour: LimitWindow(usedPct: 10)), codexLimits: nil, usage: nil, cwds: [], period: .today)
        let r = local.applying(core: core(), cwds: [])
        XCTAssertTrue(r.hasUsage)
        XCTAssertEqual(r.quotas, local.quotas)
        XCTAssertEqual(r.total.tokens, 560)
        XCTAssertEqual(r.total.messages, 9)
        XCTAssertEqual(r.models.first?.id, "claude-opus-5-5")
        XCTAssertEqual(r.projects.first?.name, "orrery")
        XCTAssertEqual(r.projects.first?.cost, 3.5)
        XCTAssertEqual(r.costs, UsageCosts(total: 3.5, today: 0.75, dailyAverage: 1.25))
    }

    func testProjectKeyResolvesToKnownCwd() {
        let key = UsageSnapshot.projectKey("/Users/dev/work/orrery")
        let c = CoreUsage(
            startDay: "d", selectedDay: nil, heroTotal: 0, dailyAverage: nil, todayCost: 0, todayVolume: 0,
            total: CoreUsageRow(id: "total", messages: 0, input: 0, output: 0, cacheRead: 0, cacheWrite: 0, cost: 0), models: [],
            projects: [CoreUsageRow(id: key, messages: 1, input: 1, output: 1, cacheRead: 0, cacheWrite: 0, cost: 0)]
        )
        let r = UsageReport.build(limits: nil, codexLimits: nil, usage: nil, cwds: [], period: .all).applying(core: c, cwds: ["/Users/dev/work/orrery"])
        XCTAssertEqual(r.projects.first?.path, "/Users/dev/work/orrery")
        XCTAssertEqual(r.projects.first?.name, "orrery")
        XCTAssertNil(r.costs?.dailyAverage)
    }

    func testMoneyText() {
        XCTAssertEqual(UsageMoney.text(3.456), "$3.46")
        XCTAssertEqual(UsageMoney.text(0), "$0.00")
    }
}
