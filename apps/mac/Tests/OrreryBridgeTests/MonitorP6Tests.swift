import XCTest
@testable import OrreryBridge

@MainActor
final class MonitorP6Tests: XCTestCase {
    func testParsesSnoozesAndPortConflicts() {
        let text = #"{"seq":1,"events":[{"type":"snooze.updated","payload":{"snoozes":{"t1":{"until":1700000000000,"since":"2026-12-15T10:00:00Z"}}}},{"type":"resources","payload":{"at":"x","conflicts":[{"port":3000,"sessionId":"t1","at":1700000000000,"holder":{"pid":42,"name":"node","sessionId":null}}]}}]}"#
        var s = MonitorState()
        s.apply(MonitorWire.parse(text)!)
        XCTAssertEqual(s.snoozes["t1"]?.since, "2026-12-15T10:00:00Z")
        XCTAssertEqual(s.portConflicts.first?.port, 3000)
        XCTAssertEqual(s.portConflicts.first?.holder?.name, "node")
    }

    func testCommandJson() {
        XCTAssertEqual(ClientCommand.note(terminalId: "t", note: "hi").json, #"{"note":"hi","terminalId":"t","type":"terminal.note"}"#)
        XCTAssertEqual(ClientCommand.note(terminalId: "t", note: nil).json, #"{"note":null,"terminalId":"t","type":"terminal.note"}"#)
        XCTAssertEqual(ClientCommand.snooze(terminalId: "t", minutes: 15).json, #"{"minutes":15,"terminalId":"t","type":"terminal.snooze"}"#)
        XCTAssertEqual(ClientCommand.snooze(terminalId: "t", minutes: nil).json, #"{"minutes":null,"terminalId":"t","type":"terminal.snooze"}"#)
    }

    func testOptimisticNoteAndSnooze() {
        var w = TerminalSession(id: "w", title: "w", status: .waiting)
        w.statusSince = "2026-12-15T10:00:00Z"
        let state = MonitorState(snapshot: MonitorSnapshot(terminals: [w, TerminalSession(id: "i", title: "i", status: .idle)], agents: []))
        var s = state
        s.apply(MonitorStore.optimistic(.note(terminalId: "w", note: "check"), state: s)!)
        XCTAssertEqual(s.terminals["w"]?.note, "check")
        XCTAssertNil(MonitorStore.optimistic(.snooze(terminalId: "i", minutes: 15), state: s))
        s.apply(MonitorStore.optimistic(.snooze(terminalId: "w", minutes: 15), state: s)!)
        XCTAssertTrue(SnoozeRules.isSnoozed(s.terminals["w"]!, in: s.snoozes, now: Date()))
        var moved = s.terminals["w"]!
        moved.statusSince = "2026-12-15T11:00:00Z"
        XCTAssertFalse(SnoozeRules.isSnoozed(moved, in: s.snoozes, now: Date()))
        s.apply(MonitorStore.optimistic(.snooze(terminalId: "w", minutes: nil), state: s)!)
        XCTAssertTrue(s.snoozes.isEmpty)
        XCTAssertNil(SnoozeRules.entry(minutes: 0, now: Date(), since: nil))
        XCTAssertEqual(NoteRules.clean("  \n "), nil)
        XCTAssertEqual(NoteRules.clean(String(repeating: "a", count: 1200))?.count, NoteRules.maxLength)
    }

    func testPinsOrderMoveAndMigrate() {
        let d = UserDefaults(suiteName: "p6-\(UUID().uuidString)")!
        d.set(["local|b", "local|a"], forKey: SessionPins.legacyKey)
        let pins = SessionPins(defaults: d)
        XCTAssertEqual(pins.order, ["local|a", "local|b"])
        pins.set(SessionRef(id: "c"), pinned: true)
        pins.move(SessionRef(id: "c"), to: SessionRef(id: "a"))
        XCTAssertEqual(pins.order, ["local|c", "local|a", "local|b"])
        pins.move(SessionRef(id: "c"), to: SessionRef(id: "b"))
        XCTAssertEqual(SessionPins(defaults: d).order, ["local|a", "local|b", "local|c"])
        XCTAssertNil(SessionPins.moved(["x"], "x", to: "x"))
    }

    func testAgeClockTicksListeners() {
        let clock = AgeClock(now: Date(timeIntervalSince1970: 0))
        var got: [Date] = []
        clock.onTick { got.append($0) }
        clock.tick(Date(timeIntervalSince1970: 10))
        XCTAssertEqual(clock.now, Date(timeIntervalSince1970: 10))
        XCTAssertEqual(got.count, 1)
        XCTAssertEqual(clock.ticks, 1)
    }
}
