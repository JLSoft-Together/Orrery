import XCTest
import OrreryBridge
@testable import FeatureUsage

final class UsageTests: XCTestCase {
    func testQuotaShowsOnlySourceData() {
        let now = Date(timeIntervalSince1970: floor(Date().timeIntervalSince1970))
        let claude = PlanLimits(fiveHour: LimitWindow(usedPct: 93, resetsAt: SampleData.iso(-3_600, now: now), forecast: LimitForecast(pctPerHour: 10, fullAt: SampleData.iso(-1_200, now: now), beforeReset: true)), updatedAt: SampleData.iso(120, now: now))
        let r = UsageReport.build(limits: claude, codexLimits: nil, usage: nil, cwds: [], period: .today, now: now)
        XCTAssertEqual(r.quotas.count, 2)
        let c = r.quotas[0]
        XCTAssertEqual(c.windows.count, 1)
        XCTAssertEqual(c.windows[0].level, .critical)
        XCTAssertEqual(c.windows[0].resetsIn, "1h 00m")
        XCTAssertEqual(c.windows[0].fullIn, "20m")
        XCTAssertTrue(c.windows[0].fullBeforeReset)
        XCTAssertEqual(c.updated, "2m")
        XCTAssertTrue(r.quotas[1].windows.isEmpty)
        XCTAssertNil(r.quotas[1].updated)
        XCTAssertFalse(r.hasUsage)
    }

    func testNoForecastNoResetMeansNoInventedText() {
        let r = UsageReport.build(limits: PlanLimits(sevenDay: LimitWindow(usedPct: 12)), codexLimits: nil, usage: nil, cwds: [], period: .all)
        let w = r.quotas[0].windows[0]
        XCTAssertNil(w.resetsIn)
        XCTAssertNil(w.fullIn)
        XCTAssertEqual(w.level, .ok)
        XCTAssertEqual(QuotaLevel.of(70), .warn)
    }

    func testProjectsMapToKnownCwdAndPeriodFilter() {
        let now = Date()
        let day = DateFormatter.usageDay.string(from: now)
        let old = DateFormatter.usageDay.string(from: now.addingTimeInterval(-10 * 86_400))
        let key = UsageSnapshot.projectKey("/Users/dev/work/orrery")
        let usage = UsageSnapshot(buckets: [
            UsageBucket(key: "a", day: day, model: "claude-opus-5-5", project: key, messages: 2, input: 100, output: 20, cacheRead: 300),
            UsageBucket(key: "b", day: old, model: "claude-sonnet-5", project: key, messages: 1, input: 50, output: 5),
            UsageBucket(key: "c", day: day, model: "claude-opus-5-5", project: "C--x-unknown-proj", messages: 1, input: 1, output: 1),
        ])
        let today = UsageReport.build(limits: nil, codexLimits: nil, usage: usage, cwds: ["/Users/dev/work/orrery"], period: .today, now: now)
        XCTAssertEqual(today.projects.first?.name, "orrery")
        XCTAssertEqual(today.projects.first?.path, "/Users/dev/work/orrery")
        XCTAssertEqual(today.projects.first?.tokens, 420)
        XCTAssertEqual(today.projects.last?.name, "C--x-unknown-proj")
        XCTAssertEqual(today.total.messages, 3)
        XCTAssertEqual(today.models.map(\.name), ["opus"])
        let all = UsageReport.build(limits: nil, codexLimits: nil, usage: usage, cwds: [], period: .all, now: now)
        XCTAssertEqual(all.total.messages, 4)
        XCTAssertEqual(all.models.count, 2)
    }

    @MainActor
    func testModelPersistsPeriod() {
        let d = UserDefaults(suiteName: "usage-\(UUID().uuidString)")!
        let m = UsageModel(defaults: d)
        XCTAssertEqual(m.period, .today)
        m.period = .week
        XCTAssertEqual(UsageModel(defaults: d).period, .week)
    }
}

final class UsageRootsTests: XCTestCase {
    func testRootsMergeProjectsIntoRepoRoot() {
        let day = DateFormatter.usageDay.string(from: Date())
        let root = UsageSnapshot.projectKey("D:\\work\\demo\\app")
        let sub = UsageSnapshot.projectKey("D:\\work\\demo\\app\\server")
        let usage = UsageSnapshot(buckets: [
            UsageBucket(key: "a", day: day, model: "m", project: root, messages: 1, input: 10, output: 1),
            UsageBucket(key: "b", day: day, model: "m", project: sub, messages: 2, input: 20, output: 2),
        ], roots: [root: root, sub: root])
        let r = UsageReport.build(limits: nil, codexLimits: nil, usage: usage, cwds: ["D:\\work\\demo\\app"], period: .today)
        XCTAssertEqual(r.projects.count, 1)
        XCTAssertEqual(r.projects[0].name, "app")
        XCTAssertEqual(r.projects[0].messages, 3)
    }
}
