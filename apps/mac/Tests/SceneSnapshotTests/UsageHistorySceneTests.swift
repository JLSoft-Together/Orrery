import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureUsage
@testable import FeatureDisk

@MainActor
final class UsageHistorySceneTests: XCTestCase {
    static let now = Format.date("2026-12-21T09:00:00Z")!
    static let utc = TimeZone(identifier: "UTC")!

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private static func row(_ id: String, _ input: Int, _ output: Int, _ cacheRead: Int, _ cacheWrite: Int, _ cost: Double, messages: Int) -> CoreUsageRow {
        CoreUsageRow(id: id, messages: messages, input: input, output: output, cacheRead: cacheRead, cacheWrite: cacheWrite, cost: cost)
    }

    private static func usageCore() -> CoreUsage {
        var detail = CoreUsageDetail()
        detail.daily = (0..<14).map { i in
            let day = "2026-12-\(String(format: "%02d", 8 + i))"
            let base = Double(300_000 + (i * 7919) % 5 * 220_000 + i * 40_000)
            return CoreUsageDay(day: day, input: base * 0.45, output: base * 0.12, cacheWrite: base * 0.2, cacheRead: base * 1.9, total: base * 0.77)
        }
        detail.visibleSeries = ["input", "output", "cacheWrite"]
        detail.seriesTotals = ["input": 6_200_000, "output": 900_000, "cacheWrite": 3_000_000, "cacheRead": 41_000_000]
        detail.models = ["claude-opus-4-1", "claude-sonnet-4-5", "claude-haiku-4-5"]
        detail.modelSlots = ["claude-opus-4-1": 1, "claude-sonnet-4-5": 2, "claude-haiku-4-5": 3]
        detail.byModel = [
            CoreUsageGroup(id: "claude-opus-4-1", value: 5_100_000, row: row("claude-opus-4-1", 3_000_000, 400_000, 0, 1_700_000, 31.2, messages: 620), unpriced: 0),
            CoreUsageGroup(id: "claude-sonnet-4-5", value: 4_000_000, row: row("claude-sonnet-4-5", 2_400_000, 350_000, 0, 1_250_000, 14.1, messages: 900), unpriced: 0),
            CoreUsageGroup(id: "claude-haiku-4-5", value: 1_800_000, row: row("claude-haiku-4-5", 800_000, 150_000, 0, 50_000, 0, messages: 300), unpriced: 2),
        ]
        detail.projectRows = (0..<12).map { i in
            let id = "/work/app/project-\(String(format: "%02d", i))"
            let tokens = 3_600_000 - i * 260_000
            return CoreProjectRow(
                id: id, folders: 1, drive: "/", tokens: tokens, value: Double(tokens), models: 1 + i % 3, activeDays: 3 + i % 9,
                lastDay: "2026-12-\(String(format: "%02d", 21 - i % 12))",
                row: row(id, tokens, 0, 0, 0, i % 5 == 0 ? 0 : Double(tokens) / 1_000_000 * 3, messages: 10 + i), unpriced: i % 5 == 0 ? 3 : 0
            )
        }
        detail.projects = detail.projectRows.map(\.id)
        detail.previous = CoreUsagePrevious(from: "2026-11-24", to: "2026-12-07", value: 9_600_000, tokens: 9_600_000)
        detail.unpriced = 2
        var core = CoreUsage(
            startDay: "2026-12-08", selectedDay: nil, heroTotal: 11_400_000, dailyAverage: 3.4, todayCost: 4.1, todayVolume: 820_000,
            total: row("total", 6_200_000, 900_000, 41_000_000, 3_000_000, 48.5, messages: 1820),
            models: detail.byModel.map(\.row), projects: detail.projectRows.map(\.row)
        )
        core.detail = detail
        return core
    }

    private func usage() -> UsageView {
        let m = UsageModel(defaults: SnapDefaults.make("scene-usage-main"))
        m.clock = { Self.now }
        let limits = PlanLimits(
            fiveHour: LimitWindow(usedPct: 42), sevenDay: LimitWindow(usedPct: 81), updatedAt: "2026-12-21T08:58:00Z", plan: "Max"
        )
        let codex = PlanLimits(fiveHour: LimitWindow(usedPct: 12), updatedAt: "2026-12-21T08:40:00Z", plan: "Pro")
        m.update(limits: limits, codexLimits: codex, usage: nil, cwds: [], core: Self.usageCore())
        return UsageView(model: m)
    }

    func testUsage() async {
        await SceneHarness.run(SceneSpec(id: "usage", width: 1280, height: 1000)) { _, _ in usage() }
    }

    func testUsageNarrow() async {
        await SceneHarness.run(SceneSpec(id: "usage", width: 375, height: 1000, themes: [.orreryDark])) { _, _ in usage() }
    }

    func testUsageWide() async {
        await SceneHarness.run(SceneSpec(id: "usage", width: 2560, height: 1000, themes: [.orreryDark])) { _, _ in usage() }
    }

    private static func iso(_ minutesBefore: Int) -> String {
        ISO8601DateFormatter().string(from: now.addingTimeInterval(-Double(minutesBefore) * 60))
    }

    private static func record(_ i: Int, _ title: String, _ cwd: String, start: Int, minutes: Int) -> String {
        #"{"id":"r\#(i)","title":"\#(title)","cwd":"\#(cwd)","sessionId":"00000000-0000-4000-8000-0000000000\#(String(format: "%02d", i))","startedAt":"\#(iso(start))","endedAt":"\#(iso(start - minutes))","inputTokens":1200,"outputTokens":300,"cacheReadTokens":0,"subagents":0}"#
    }

    private static func feed() -> HistoryFeed {
        let days = (0..<7).map { d -> String in
            let hours = (0..<24).map { h in (9...18).contains(h) ? ((h * 7 + d * 3) % 9) : (h == 21 ? 2 : 0) }
            return #"{"day":"2026-12-\#(String(format: "%02d", 15 + d))","hours":\#(hours)}"#
        }
        let tools = [("Bash", 214, 9), ("Edit", 160, 3), ("Read", 131, 0), ("Grep", 88, 1), ("Write", 41, 0), ("Task", 12, 2)]
            .map { #"{"name":"\#($0.0)","n":\#($0.1),"errors":\#($0.2)}"# }
        let lanes = [
            #"{"id":"t1","title":"orrery native","segments":[{"from":"\#(iso(150))","to":"\#(iso(100))","status":"working"},{"from":"\#(iso(100))","to":"\#(iso(80))","status":"waiting"},{"from":"\#(iso(80))","status":"working"}]}"#,
            #"{"id":"t2","title":"phone relay","segments":[{"from":"\#(iso(120))","to":"\#(iso(70))","status":"working"},{"from":"\#(iso(70))","to":"\#(iso(40))","status":"idle"}]}"#,
        ]
        let records = [
            record(1, "Fix rail fold overflow", "/w/orrery", start: 600, minutes: 42),
            record(2, "Relay reconnect backoff", "/w/relay", start: 520, minutes: 65),
            record(3, "Theme token audit", "/w/orrery", start: 400, minutes: 30),
            record(4, "Disk treemap labels", "/w/orrery", start: 330, minutes: 55),
            record(5, "Release notes", "/w/docs", start: 250, minutes: 18),
        ]
        var events = [#"{"type":"history.data","payload":{"sessions":[]}}"#]
        events += records.map { #"{"type":"history.added","payload":\#($0)}"# }
        events.append(#"{"type":"heatmap.data","payload":{"days":[\#(days.joined(separator: ","))]}}"#)
        events.append(#"{"type":"toolstats.data","payload":{"days":7,"project":null,"projects":[],"tools":[\#(tools.joined(separator: ","))],"skills":[],"agents":[],"mcp":[],"used30":{"skills":[],"mcp":[]}}}"#)
        events.append(#"{"type":"timeline.data","payload":{"day":"2026-12-21","lanes":[\#(lanes.joined(separator: ","))]}}"#)
        var st = MonitorState()
        for e in events { st.apply(MonitorWire.parse(#"{"events":[\#(e)]}"#)!) }
        return st.history
    }

    private func history() -> HistoryView {
        let live = [
            HistorySession(id: "t1", title: "orrery native", project: "orrery", status: .working, startedAt: Self.iso(150), endedAt: nil),
            HistorySession(id: "t2", title: "phone relay", project: "relay", status: .idle, startedAt: Self.iso(120), endedAt: nil),
        ]
        let m = HistoryModel(timeZone: Self.utc)
        m.update(sessions: live, spans: [], feed: Self.feed(), now: Self.now)
        return HistoryView(model: m)
    }

    func testHistory() async {
        await SceneHarness.run(SceneSpec(id: "history", width: 1280, height: 1100)) { _, _ in history() }
    }

    func testHistoryNarrow() async {
        await SceneHarness.run(SceneSpec(id: "history", width: 375, height: 1100, themes: [.orreryDark])) { _, _ in history() }
    }
}
