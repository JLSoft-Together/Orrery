import XCTest
import OrreryBridge
@testable import FeatureTerminal

final class MarksPresentationTests: XCTestCase {
    func marks() -> ShellMarks {
        var delta = HubMarks()
        delta.finished = [
            HubCommand(id: 1, trusted: true, command: "ls -la", exitCode: 0, elapsedMs: 1500, endedAt: 10, line: 3),
            HubCommand(id: 2, trusted: true, command: "make\ntest", exitCode: 2, elapsedMs: 0, endedAt: 20, line: 9),
        ]
        delta.bookmarks = [HubBookmark(id: 7, kind: "manual", line: 9, detail: "build broke"), HubBookmark(id: 6, kind: "manual", line: 3, detail: "")]
        delta.history = [HubHistoryEntry(command: "git status", code: 0, ms: 90_000, at: 1), HubHistoryEntry(command: "false", code: 1, ms: 5, at: 2)]
        delta.running = 3
        delta.runningChanged = true
        var m = ShellMarks()
        m.apply(delta)
        return m
    }

    func testCommandsNewestFirstWithStatusAndBookmarkFlag() {
        let p = MarksPresentation.make(marks())
        XCTAssertEqual(p.commands.map(\.id), [2, 1])
        XCTAssertEqual(p.commands[0].status, .error)
        XCTAssertEqual(p.commands[0].exitCode, 2)
        XCTAssertEqual(p.commands[0].command, "make test")
        XCTAssertNil(p.commands[0].elapsed)
        XCTAssertTrue(p.commands[0].bookmarked)
        XCTAssertEqual(p.commands[1].status, .done)
        XCTAssertEqual(p.commands[1].elapsed, "2s")
        XCTAssertTrue(p.running)
    }

    func testBookmarksSortedByLineAndHistoryNewestFirst() {
        let p = MarksPresentation.make(marks())
        XCTAssertEqual(p.bookmarks.map(\.line), [3, 9])
        XCTAssertEqual(p.history.map(\.command), ["false", "git status"])
        XCTAssertEqual(p.history[0].status, .error)
        XCTAssertEqual(p.history[1].elapsed, "1m 30s")
    }

    func testEmptyAndCap() {
        XCTAssertTrue(MarksPresentation.make(ShellMarks()).isEmpty)
        var delta = HubMarks()
        delta.finished = (1...120).map { HubCommand(id: UInt64($0), trusted: true, command: "c\($0)", exitCode: 0, elapsedMs: 1, endedAt: 0, line: $0) }
        var m = ShellMarks()
        m.apply(delta)
        let p = MarksPresentation.make(m)
        XCTAssertEqual(p.commands.count, MarksPresentation.rowCap)
        XCTAssertEqual(p.commands.first?.command, "c120")
    }
}
