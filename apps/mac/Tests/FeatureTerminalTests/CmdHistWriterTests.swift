import XCTest
import OrreryBridge
@testable import FeatureTerminal

final class CmdHistWriterTests: XCTestCase {
    fileprivate final class Sink: @unchecked Sendable {
        private let lock = NSLock()
        private var rows: [UInt64] = []
        func add(_ at: UInt64) { lock.lock(); rows.append(at); lock.unlock() }
        var added: [UInt64] { lock.lock(); defer { lock.unlock() }; return rows }
    }

    private func entry(_ at: UInt64) -> HubHistoryEntry { HubHistoryEntry(command: "c\(at)", code: 0, ms: 1, at: at) }

    func testBacklogAlreadyStoredIsNotAddedAgain() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        let stored = [CmdHistEntry(cmd: "c2", code: 0, ms: 1, at: 2), CmdHistEntry(cmd: "c1", code: 0, ms: 1, at: 1)]
        await writer.record(project: "/p", [entry(1), entry(2), entry(3)], list: { _ in stored }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [3])
        await writer.record(project: "/p", [entry(3), entry(4)], list: { _ in XCTFail(); return nil }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [3, 4])
    }

    func testListFailureAddsNothingAndRetriesLater() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        await writer.record(project: "/p", [entry(1)], list: { _ in nil }, add: { _, e in sink.add(e.at) })
        XCTAssertTrue(sink.added.isEmpty)
        await writer.record(project: "/p", [entry(1)], list: { _ in [] }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [1])
    }

    func testFullStoreDropsEntriesOlderThanOldestStored() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        let stored = (0..<CmdHistRules.maxRows).map { CmdHistEntry(cmd: "c\($0)", code: 0, ms: 1, at: UInt64(100 + $0)) }
        await writer.record(project: "/p", [entry(50), entry(150), entry(500)], list: { _ in stored }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [500])
    }

    func testEntriesAddedInAscendingOrder() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        await writer.record(project: "/p", [entry(9), entry(5), entry(7)], list: { _ in [] }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [5, 7, 9])
    }
}

extension CmdHistWriterTests {
    func testRemovedEntryIsNotResurrectedAfterRestart() async {
        let sink = Sink()
        let tomb = CmdHistTombstones()
        tomb.add("/p", 2)
        let writer = CmdHistWriter(tombstones: tomb)
        let stored = [CmdHistEntry(cmd: "c1", code: 0, ms: 1, at: 1)]
        await writer.record(project: "/p", [HubHistoryEntry(command: "c1", code: 0, ms: 1, at: 1), HubHistoryEntry(command: "c2", code: 0, ms: 1, at: 2), HubHistoryEntry(command: "c3", code: 0, ms: 1, at: 3)], list: { _ in stored }, add: { _, e in sink.add(e.at) })
        XCTAssertEqual(sink.added, [3])
    }

    func testForgetBlocksLaterReplay() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        await writer.record(project: "/p", [], list: { _ in [] }, add: { _, _ in })
        await writer.forget(project: "/p", at: 7)
        await writer.record(project: "/p", [HubHistoryEntry(command: "c7", code: 0, ms: 1, at: 7)], list: { _ in [] }, add: { _, e in sink.add(e.at) })
        XCTAssertTrue(sink.added.isEmpty)
    }

    func testOlderReplayOfNewestRepeatedCommandIsSkipped() async {
        let sink = Sink()
        let writer = CmdHistWriter()
        let stored = [CmdHistEntry(cmd: "make", code: 0, ms: 1, at: 9)]
        await writer.record(project: "/p", [HubHistoryEntry(command: "make", code: 0, ms: 1, at: 5), HubHistoryEntry(command: "make", code: 0, ms: 1, at: 9)], list: { _ in stored }, add: { _, e in sink.add(e.at) })
        XCTAssertTrue(sink.added.isEmpty)
    }
}
