import XCTest
import OrreryBridge
@testable import FeatureOrbit

@MainActor
final class BoardTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)

    func inputs(_ snap: MonitorSnapshot) -> [OrbitMachineInput] {
        [OrbitMachineInput(info: Self.local, state: MonitorState(snapshot: snap))]
    }

    func term(_ id: String, _ status: SessionStatus, since: String? = nil) -> TerminalSession {
        var t = TerminalSession(id: id, title: id, cwd: "/w/\(id)", status: status, lastActivityAt: since)
        t.statusSince = since
        return t
    }

    func testBoardColumnsAndStrips() {
        let snap = MonitorSnapshot(terminals: [term("a", .working), term("b", .waiting), term("c", .idle)], agents: [])
        let cards = OrbitCardBuilder.cards(inputs(snap), pins: [])
        let cols = BoardBuilder.columns(cards, expanded: [])
        XCTAssertEqual(cols.map(\.kind), [.running, .needs, .failed, .done])
        XCTAssertEqual(cols.map(\.cards.count), [1, 1, 0, 1])
        XCTAssertEqual(cols.map(\.strip), [false, false, true, false])
        XCTAssertFalse(BoardBuilder.columns(cards, expanded: [.failed])[2].strip)
    }

    func testFailedGoesToFailedColumn() {
        let snap = MonitorSnapshot(terminals: [term("x", .error)], agents: [])
        let cards = OrbitCardBuilder.cards(inputs(snap), pins: [])
        XCTAssertEqual(BoardColumnKind.of(cards[0]), .failed)
    }

    func testModelToggleStrip() {
        let m = OrbitModel(defaults: UserDefaults(suiteName: "board-\(UUID().uuidString)")!)
        m.update(inputs(MonitorSnapshot(terminals: [term("a", .working)], agents: [])), pins: [])
        XCTAssertTrue(m.board.first { $0.kind == .needs }!.strip)
        m.toggleStrip(.needs)
        XCTAssertFalse(m.board.first { $0.kind == .needs }!.strip)
        m.toggleStrip(.needs)
        XCTAssertTrue(m.board.first { $0.kind == .needs }!.strip)
    }

    func testCommandRowsSortedLongestFirst() {
        let now = Date()
        var a1 = Agent(id: "m1", terminalId: "a", role: .main, status: .working, currentTool: "Bash")
        a1.currentToolSummary = "cargo test"
        a1.currentToolStartedAt = SampleData.iso(30, now: now)
        var a2 = Agent(id: "s1", terminalId: "a", role: .subagent, status: .working, currentTool: "Read")
        a2.currentToolStartedAt = SampleData.iso(300, now: now)
        let a3 = Agent(id: "m2", terminalId: "b", role: .main, status: .waiting, currentTool: "Bash")
        let a4 = Agent(id: "m3", terminalId: "c", role: .main, status: .idle, currentTool: "Bash")
        let snap = MonitorSnapshot(terminals: [term("a", .working), term("b", .waiting), term("c", .idle)], agents: [a1, a2, a3, a4])
        let rows = CommandRows.build(inputs(snap))
        XCTAssertEqual(rows.map(\.tool), ["Read", "Bash", "Bash"])
        XCTAssertEqual(rows[1].command, "cargo test")
        XCTAssertTrue(rows[2].waiting)
        XCTAssertNil(rows[2].startedAt)
        XCTAssertEqual(CommandRows.longest(rows)?.tool, "Read")
        XCTAssertTrue(rows[0].subagent)
    }

    func testCompactGroupsSnoozedLastAndLongWait() {
        let now = Date()
        let old = SampleData.iso(600, now: now)
        let fresh = SampleData.iso(30, now: now)
        var snap = MonitorSnapshot(terminals: [term("w1", .waiting, since: fresh), term("w2", .waiting, since: old), term("r", .working), term("i", .idle)], agents: [])
        snap.snoozes = ["w2": SnoozeEntry(until: (now.timeIntervalSince1970 + 600) * 1000, since: old)]
        let cards = OrbitCardBuilder.cards(inputs(snap), pins: [])
        let g = CompactGroups.build(cards, now: now)
        XCTAssertEqual(g.waiting.map(\.ref.id), ["w1", "w2"])
        XCTAssertEqual(g.running.map(\.ref.id), ["r"])
        XCTAssertEqual(g.other.map(\.ref.id), ["i"])
        XCTAssertTrue(CompactGroups.isLong(g.waiting[1], now: now))
        XCTAssertFalse(CompactGroups.isLong(g.waiting[0], now: now))
        XCTAssertTrue(g.waiting[1].snoozed(at: now))
    }

    func testAwayTrackerSummaries() {
        let t0 = Date()
        var tracker = AwayTracker()
        let start = MonitorSnapshot(terminals: [term("a", .working), term("b", .working)], agents: [])
        tracker.observe(inputs(start))
        tracker.leave(now: t0, limit: 10)
        var later = MonitorSnapshot(terminals: [term("a", .idle), term("b", .waiting, since: SampleData.iso(10, now: t0))], agents: [])
        later.activity = [ActivityEvent(id: "e1", at: ISO8601DateFormatter().string(from: t0.addingTimeInterval(30)), kind: "terminal.started")]
        tracker.observe(inputs(later))
        let s = tracker.back(now: t0.addingTimeInterval(300), inputs: inputs(later), limit: 22)
        XCTAssertEqual(s?.minutes, 5)
        XCTAssertEqual(s?.done.map(\.ref.id), ["a"])
        XCTAssertEqual(s?.waiting.map(\.ref.id), ["b"])
        XCTAssertEqual(s?.facts.started, 1)
        XCTAssertEqual(s?.limitDelta, 12)
        XCTAssertNil(tracker.awaySince)
    }

    func testAwayTooShortOrQuietGivesNothing() {
        let t0 = Date()
        var tracker = AwayTracker()
        let snap = MonitorSnapshot(terminals: [term("a", .idle)], agents: [])
        tracker.observe(inputs(snap))
        tracker.leave(now: t0, limit: nil)
        XCTAssertNil(tracker.back(now: t0.addingTimeInterval(60), inputs: inputs(snap), limit: nil))
        tracker.leave(now: t0, limit: nil)
        XCTAssertNil(tracker.back(now: t0.addingTimeInterval(600), inputs: inputs(snap), limit: nil))
    }
}
