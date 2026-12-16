import XCTest
import OrreryBridge
@testable import FeatureOrbit

@MainActor
final class BoardCardInfoTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)

    func inputs(_ snap: MonitorSnapshot) -> [OrbitMachineInput] {
        [OrbitMachineInput(info: Self.local, state: MonitorState(snapshot: snap))]
    }

    func testMonogramToneMatchesWebHash() {
        XCTAssertEqual(ProjectMonogram.tone("abc"), 2)
        XCTAssertEqual(ProjectMonogram.tone(""), 0)
        XCTAssertTrue((0..<8).contains(ProjectMonogram.tone("Orrery")))
    }

    func testMonogramLetter() {
        XCTAssertEqual(ProjectMonogram.letter("  orrery"), "O")
        XCTAssertEqual(ProjectMonogram.letter("-_7x"), "7")
        XCTAssertEqual(ProjectMonogram.letter("---"), "?")
        XCTAssertEqual(ProjectMonogram.of("zeta").letter, "Z")
    }

    func testContextMeterTones() {
        XCTAssertNil(ContextMeter.of(tokens: nil, window: 100))
        XCTAssertNil(ContextMeter.of(tokens: 0, window: 100))
        XCTAssertNil(ContextMeter.of(tokens: 10, window: 0))
        XCTAssertEqual(ContextMeter.of(tokens: 50, window: 100)?.tone, .ok)
        XCTAssertEqual(ContextMeter.of(tokens: 80, window: 100)?.tone, .warn)
        XCTAssertEqual(ContextMeter.of(tokens: 101, window: 100)?.tone, .over)
        XCTAssertEqual(ContextMeter.of(tokens: 150, window: 100)?.fraction, 1)
        XCTAssertFalse(ContextMeter.of(tokens: 50, window: 100)!.showsLabel)
        XCTAssertTrue(ContextMeter.of(tokens: 90, window: 100)!.showsLabel)
        XCTAssertEqual(ContextMeter.of(tokens: 160_000, window: 200_000)?.label, "160k / 200k")
    }

    func testCardCarriesContextAndSubagents() {
        var main = Agent(id: "m", terminalId: "a", role: .main, status: .working, currentTool: "Bash")
        main.contextTokens = 170_000
        main.contextWindow = 200_000
        var sub = Agent(id: "s", terminalId: "a", role: .subagent, name: "reviewer", status: .working, currentTool: "Read")
        sub.startedAt = "2026-01-01T00:00:00Z"
        let t = TerminalSession(id: "a", title: "a", cwd: "/w/a", provider: .claude, status: .working)
        let cards = OrbitCardBuilder.cards(inputs(MonitorSnapshot(terminals: [t], agents: [main, sub])), pins: [])
        XCTAssertEqual(ContextMeter.of(cards[0])?.tone, .warn)
        XCTAssertEqual(cards[0].subagentEntries.map(\.name), ["reviewer"])
        XCTAssertEqual(cards[0].subagentEntries[0].tool, "Read")
        XCTAssertTrue(cards[0].subagentEntries[0].live)
    }

    func ended(_ id: String, at: Date, files: Int = 0) -> OrbitCard {
        var t = TerminalSession(id: id, title: id, cwd: "/w/\(id)", provider: .claude, status: .done)
        t.endedAt = SampleData.iso(at.timeIntervalSinceNow * -1, now: Date())
        if files > 0 { t.diff = GitDiffStat(files: files, insertions: 1, deletions: 0) }
        return OrbitCardBuilder.cards(inputs(MonitorSnapshot(terminals: [t], agents: [])), pins: [])[0]
    }

    func testDoneTimelineOnlyToday() {
        let now = Date()
        let cal = Calendar.current
        let start = cal.startOfDay(for: now)
        let todayEarly = start.addingTimeInterval(60)
        let yesterday = start.addingTimeInterval(-3600)
        let rows = DoneTimeline.rows([
            ended("old", at: yesterday), ended("early", at: todayEarly, files: 3), ended("late", at: now.addingTimeInterval(-30)),
        ], now: now)
        XCTAssertEqual(rows.count, 2)
        XCTAssertTrue(rows[0].id.hasSuffix("late"))
        XCTAssertEqual(rows[1].files, 3)
        XCTAssertEqual(rows[1].time, Format.clock(todayEarly))
        XCTAssertEqual(rows[1].project, "early")
    }

    func testDoneSplit() {
        let now = Date()
        let rows = (0..<5).map { ended("s\($0)", at: now.addingTimeInterval(Double(-$0))) }
        let list = DoneTimeline.rows(rows, now: now)
        let s = DoneTimeline.split(list, expanded: false)
        XCTAssertEqual(s.shown.count, 3)
        XCTAssertEqual(s.more, 2)
        let all = DoneTimeline.split(list, expanded: true)
        XCTAssertEqual(all.shown.count, 5)
        XCTAssertEqual(all.more, 0)
        XCTAssertEqual(DoneTimeline.split(Array(list.prefix(3)), expanded: false).more, 0)
    }

    func testFailedEndedNotInTimeline() {
        var t = TerminalSession(id: "e", title: "e", cwd: "/w/e", provider: .claude, status: .error)
        t.endedAt = SampleData.iso(10, now: Date())
        let cards = OrbitCardBuilder.cards(inputs(MonitorSnapshot(terminals: [t], agents: [])), pins: [])
        XCTAssertTrue(DoneTimeline.rows(cards, now: Date()).isEmpty)
    }

    func testExternalOwnerWalksParents() {
        let parents = [500: 400, 400: 300, 300: 200, 200: 1]
        let found = ExternalOwner.find(from: 500, parent: { parents[$0] }, isApp: { $0 == 300 })
        XCTAssertEqual(found, 300)
        XCTAssertNil(ExternalOwner.find(from: 500, parent: { parents[$0] }, isApp: { _ in false }))
        XCTAssertEqual(ExternalOwner.find(from: 300, parent: { parents[$0] }, isApp: { $0 == 300 }), 300)
        XCTAssertNil(ExternalOwner.find(from: 5, parent: { _ in 5 }, isApp: { _ in false }))
        XCTAssertNil(ExternalOwner.find(from: 1, parent: { _ in nil }, isApp: { _ in true }))
    }

    func testActionsActivateJumpsOnlyForLocalPid() {
        var opened = 0
        var jumped = 0
        var actions = OrbitActions(open: { _ in opened += 1 }, viewChanges: { _ in }, menu: { _ in [] }, rename: { _, _ in }, togglePin: { _ in }, stop: { _ in }, dismiss: { _ in })
        actions.jump = { _ in jumped += 1; return true }
        var t = TerminalSession(id: "j", title: "j", cwd: "/w/j", provider: .claude, status: .working)
        var cards = OrbitCardBuilder.cards(inputs(MonitorSnapshot(terminals: [t], agents: [])), pins: [])
        actions.activate(cards[0])
        XCTAssertEqual([opened, jumped], [1, 0])
        t.processId = 42
        cards = OrbitCardBuilder.cards(inputs(MonitorSnapshot(terminals: [t], agents: [])), pins: [])
        actions.activate(cards[0])
        XCTAssertEqual([opened, jumped], [1, 1])
        actions.jump = { _ in false }
        actions.activate(cards[0])
        XCTAssertEqual(opened, 2)
    }
}
