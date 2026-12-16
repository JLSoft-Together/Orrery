import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class HistoryEntitiesTests: XCTestCase {
    static let record = #"{"id":"r1","title":"One","endedAt":"2026-12-16T10:00:00.000Z","inputTokens":1,"outputTokens":2,"cacheReadTokens":3,"subagents":0}"#

    func testHistoryPartsReachTheFeed() {
        let h = HistoryEntitiesDto(sessions: [Self.record], timeline: nil, heatmap: #"{"days":[]}"#, toolStats: #"{"days":7,"tools":[]}"#)
        let e = CoreEntities(frame: CoreEntitiesTests.frame(entities: CoreEntitiesTests.parts(history: h)))!
        XCTAssertFalse(e.isEmpty)
        var s = MonitorState()
        s.apply(e)
        XCTAssertTrue(s.history.loaded)
        XCTAssertEqual(s.history.sessions, [Self.record])
        XCTAssertEqual(s.history.heatmap, #"{"days":[]}"#)
        XCTAssertEqual(s.history.toolStats, #"{"days":7,"tools":[]}"#)
        XCTAssertNil(s.history.timeline)
    }

    func testNoHistoryPartsLeaveTheFeedAlone() {
        let e = CoreEntities(frame: CoreEntitiesTests.frame(entities: CoreEntitiesTests.parts(favorites: "[]")))!
        XCTAssertTrue(e.history.isEmpty)
        var s = MonitorState()
        s.apply(e)
        XCTAssertFalse(s.history.loaded)
    }
}
