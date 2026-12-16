import XCTest
import OrreryBridge
@testable import FeatureOrbit

@MainActor
final class MonitorSignalsTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)
    static let now = Date(timeIntervalSince1970: 1_781_690_400)

    func iso(_ offset: TimeInterval) -> String {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f.string(from: Self.now.addingTimeInterval(offset))
    }

    func model() -> OrbitModel {
        OrbitModel(defaults: UserDefaults(suiteName: "signals-\(UUID().uuidString)")!)
    }

    func inputs(_ snap: MonitorSnapshot) -> [OrbitMachineInput] {
        [OrbitMachineInput(info: Self.local, state: MonitorState(snapshot: snap))]
    }

    func state(terminal: TerminalSession, agents: [Agent] = [], activity: [ActivityEvent] = []) -> MonitorState {
        MonitorState(snapshot: MonitorSnapshot(terminals: [terminal], agents: agents, activity: activity))
    }

    func testAgentGroupingOrdersProvidersAndKeepsEveryCard() {
        let snap = SampleData.fixtureSnapshot()
        let m = model()
        m.update(inputs(snap), pins: [])
        m.grouping = .agent
        let keys = m.sections.map(\.id)
        XCTAssertEqual(keys, keys.sorted { order($0) < order($1) })
        XCTAssertTrue(m.sections.allSatisfy { $0.provider != nil })
        XCTAssertEqual(Set(m.sections.flatMap(\.cards).map(\.id)), Set(m.cards.map(\.id)))
        for s in m.sections { XCTAssertTrue(s.cards.allSatisfy { $0.provider == s.provider }) }
    }

    func order(_ id: String) -> Int {
        ["a:claude", "a:codex", "a:deepseek", "a:shell"].firstIndex(of: id) ?? 9
    }

    func testProjectFilterOnlyForStatusGroupingAndResetsWhenProjectGone() {
        let snap = SampleData.fixtureSnapshot()
        let m = model()
        m.update(inputs(snap), pins: [])
        XCTAssertGreaterThan(m.projects.count, 1)
        XCTAssertTrue(m.projectFilterOn)
        let target = m.projects[0]
        m.filter.project = target
        XCTAssertTrue(m.sections.flatMap(\.cards).allSatisfy { $0.project == target })
        XCTAssertLessThan(m.shownCount, m.cards.count)
        m.grouping = .project
        m.layout = .grid
        XCTAssertFalse(m.projectFilterOn)
        XCTAssertEqual(m.shownCount, m.cards.count)
        m.layout = .board
        XCTAssertTrue(m.projectFilterOn)
        var fewer = snap
        fewer.terminals.removeAll { Format.lastPathComponent($0.cwd) == target }
        fewer.agents.removeAll { a in !fewer.terminals.contains { $0.id == a.terminalId } }
        m.update(inputs(fewer), pins: [])
        XCTAssertNil(m.filter.project)
    }

    func testLocalOnlyRenameAndNotice() async {
        let m = model()
        m.beginRename(SessionRef(machine: "peer", id: "x"))
        XCTAssertNil(m.renaming)
        m.flash("copied")
        XCTAssertEqual(m.notice, OrbitNotice(text: "copied", error: false))
        m.flash("bad", error: true)
        XCTAssertEqual(m.notice?.error, true)
        XCTAssertEqual(OrbitNotice.okSeconds, 1.8)
        XCTAssertEqual(OrbitNotice.errorSeconds, 4.0)
    }

    func testQuietCompactDeniedAndEndedHasNoSignals() {
        var t = TerminalSession(id: "q", title: "t", status: .working, lastActivityAt: iso(-15 * 60))
        t.compactingSince = iso(-30)
        t.compactTrigger = "auto"
        t.deniedCount = 2
        t.deniedTools = ["Bash"]
        let s = CardSignalsBuilder.build(t, state: state(terminal: t), now: Self.now, stuckMinutes: 10)
        XCTAssertNotNil(s.quiet)
        XCTAssertTrue(s.compactAuto)
        XCTAssertEqual(s.deniedCount, 2)
        XCTAssertFalse(s.isEmpty)
        XCTAssertNil(CardSignalsBuilder.build(t, state: state(terminal: t), now: Self.now, stuckMinutes: 0).quiet)
        t.status = .stale
        t.endedAt = iso(-5)
        XCTAssertTrue(CardSignalsBuilder.build(t, state: state(terminal: t), now: Self.now, stuckMinutes: 10).isEmpty)
    }

    func testErrorLoopNeedsFiveFailuresAndHalfOfCalls() {
        func failed(_ i: Int) -> ActivityEvent { ActivityEvent(id: "f\(i)", at: iso(-Double(i) * 10), kind: "tool.failed", terminalId: "l", data: ActivityData(tool: "Bash")) }
        func started(_ i: Int) -> ActivityEvent { ActivityEvent(id: "s\(i)", at: iso(-Double(i) * 10), kind: "tool.started", terminalId: "l") }
        let loop = MonitorAttention.loop((0..<5).map(failed) + (0..<4).map(started), now: Self.now)
        XCTAssertEqual(loop?.failures, 5)
        XCTAssertEqual(loop?.tool, "Bash")
        XCTAssertNil(MonitorAttention.loop((0..<4).map(failed), now: Self.now))
        XCTAssertNil(MonitorAttention.loop((0..<5).map(failed) + (0..<20).map(started), now: Self.now))
        let old = (0..<6).map { i in ActivityEvent(id: "o\(i)", at: iso(-600), kind: "tool.failed", terminalId: "l") }
        XCTAssertNil(MonitorAttention.loop(old, now: Self.now))
    }

    func testCacheSignalGoesColdThroughCore() {
        var t = TerminalSession(id: "c", title: "t", status: .idle)
        t.lastActivityAt = iso(-10)
        var a = Agent(id: "c:main", terminalId: "c", role: .main, model: "claude-sonnet-4-5", status: .idle)
        a.cacheAt = iso(-60)
        a.cacheTtl = "5m"
        a.contextTokens = 120_000
        let warm = MonitorAttention.cache(agent: a, terminal: t, now: Self.now)
        XCTAssertEqual(warm?.expired, false)
        XCTAssertEqual(warm?.tokens, 120_000)
        let cold = MonitorAttention.cache(agent: a, terminal: t, now: Self.now.addingTimeInterval(600))
        XCTAssertEqual(cold?.expired, true)
        t.status = .working
        XCTAssertNil(MonitorAttention.cache(agent: a, terminal: t, now: Self.now))
        XCTAssertNil(MonitorAttention.cache(agent: nil, terminal: t, now: Self.now))
    }

    func testSensitiveHitsSortIgnoreAndOpenRules() {
        let t = TerminalSession(id: "s", title: "t", status: .working)
        func hit(_ i: Int, rule: String, file: String?) -> ActivityEvent {
            ActivityEvent(
                id: "h\(i)", at: iso(Double(i)), kind: "sensitive", terminalId: "s",
                data: ActivityData(tool: "Edit", path: ".env", project: "/Users/dev/app", rule: rule, file: file)
            )
        }
        let events = [hit(1, rule: ".env*", file: "/Users/dev/app/.env"), hit(2, rule: "outside-project", file: "/etc/hosts"), hit(3, rule: "rm-rf", file: nil)]
        let s = CardSignalsBuilder.build(t, state: state(terminal: t, activity: events), now: Self.now, stuckMinutes: 10)
        XCTAssertEqual(s.sensitive.map(\.id), ["h3", "h2", "h1"])
        XCTAssertEqual(s.sensitive.map(\.canOpen), [false, false, true])
        let ignored = CardSignalsBuilder.build(t, state: state(terminal: t, activity: events), now: Self.now, stuckMinutes: 10, ignored: ["/Users/dev/app|rm-rf"])
        XCTAssertEqual(ignored.sensitiveTotal, 2)
        XCTAssertEqual(SensitiveRuleText.key("rm-rf"), "sensitive.rule.rm-rf")
        XCTAssertNil(SensitiveRuleText.key(".env*"))
        XCTAssertEqual(SensitiveRuleText.custom("custom:*.secret"), "*.secret")
    }

    func testLanesViaCoreGroupByAgent() {
        let rows = [
            LaneSourceRow(id: "a", status: "working", provider: "codex"),
            LaneSourceRow(id: "b", status: "waiting", provider: "claude"),
            LaneSourceRow(id: "c", status: "stale", provider: "claude"),
        ]
        let lanes = MonitorAttention.lanes(rows, byAgent: true)
        XCTAssertEqual(lanes.map(\.key), ["claude", "codex"])
        XCTAssertEqual(lanes[0].needs, 1)
        XCTAssertEqual(lanes[0].ended, ["c"])
    }
}
