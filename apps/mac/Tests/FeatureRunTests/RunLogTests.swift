import XCTest
@testable import FeatureRun

final class RunLogTests: XCTestCase {
    func testBufferCapsAtFiveThousandAndCountsDropped() {
        XCTAssertEqual(LogBuffer.cap, 5000)
        var b = LogBuffer()
        b.append((0..<4000).map { RunLogLine(text: "a\($0)") })
        b.append((0..<2000).map { RunLogLine(text: "b\($0)") })
        XCTAssertEqual(b.count, 5000)
        XCTAssertEqual(b.dropped, 1000)
        XCTAssertEqual(b.lines.first?.text, "a1000")
        XCTAssertEqual(b.lines.last?.text, "b1999")
        b.clear()
        XCTAssertTrue(b.isEmpty)
        XCTAssertEqual(b.dropped, 1000)
    }

    func testSmallCapDropsOldest() {
        var b = LogBuffer(capacity: 3)
        b.append(["one", "two", "three", "four"].map { RunLogLine(text: $0) })
        XCTAssertEqual(b.lines.map(\.text), ["two", "three", "four"])
        XCTAssertEqual(b.dropped, 1)
    }

    private func session(_ id: String, _ state: String, _ type: String, _ at: Double) -> RunEvent {
        .session(RunSession(id: id, type: type, state: state, startedAt: at))
    }

    func testTrackerFollowsNewestSession() {
        var t = RunTracker()
        XCTAssertEqual(t.phase, .idle)
        XCTAssertNil(t.progress)
        t.apply(session("a", "building", "android", 1))
        XCTAssertEqual(t.phase, .building)
        XCTAssertEqual(t.progress ?? 0, 1.0 / 3.0, accuracy: 0.0001)
        t.apply(session("a", "installing", "android", 1))
        XCTAssertEqual(t.progress ?? 0, 2.0 / 3.0, accuracy: 0.0001)
        t.apply(session("a", "running", "android", 1))
        XCTAssertEqual(t.progress, 1)
        XCTAssertEqual(t.liveId, "a")
        t.apply(session("b", "failed", "flutter", 2))
        XCTAssertEqual(t.phase, .failed)
        XCTAssertNil(t.progress)
        XCTAssertNil(t.liveId)
        t.apply(.devices([]))
        XCTAssertEqual(t.sessions.count, 2)
    }
}
