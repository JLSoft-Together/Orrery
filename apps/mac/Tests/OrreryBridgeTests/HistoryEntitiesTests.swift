import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class HistoryEntitiesTests: XCTestCase {
    static let record = #"{"id":"r1","title":"One","endedAt":"2026-12-16T10:00:00.000Z","inputTokens":1,"outputTokens":2,"cacheReadTokens":3,"subagents":0}"#

    func testHistoryPartsReachTheFeed() {
        let h = HistoryEntitiesDto(sessions: [Self.record], timeline: nil, heatmap: #"{"days":[]}"#, toolStats: #"{"days":7,"tools":[]}"#, promptSearch: nil)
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

    func testPromptSearchPartReachesTheFeedAndDecodes() {
        let text = #"{"searchId":"s1","hits":[{"sessionId":"11111111-2222-3333-4444-555555555555","cwd":"/w/app","cwdExists":true,"lastAt":"2026-12-16T10:00:00.000Z","matches":2,"snippets":["fix the bug"],"title":"T"}],"filesDone":3,"filesTotal":5,"state":null}"#
        let h = HistoryEntitiesDto(sessions: nil, timeline: nil, heatmap: nil, toolStats: nil, promptSearch: text)
        let e = CoreEntities(frame: CoreEntitiesTests.frame(entities: CoreEntitiesTests.parts(history: h)))!
        var s = MonitorState()
        s.apply(e)
        XCTAssertEqual(s.history.promptSearch, text)
        let r = PromptSearchResult.decode(s.history.promptSearch)
        XCTAssertEqual(r?.hits.first?.snippets, ["fix the bug"])
        XCTAssertEqual(r?.filesTotal, 5)
        XCTAssertNil(r?.state)
    }

    func testPromptSearchCommandsEncode() {
        let start = ClientCommand.promptSearchStart(searchId: "s-1", query: "fix", days: 30, project: nil).json
        XCTAssertTrue(start.contains(#""type":"promptSearch.start""#))
        XCTAssertTrue(start.contains(#""days":30"#))
        XCTAssertTrue(start.contains(#""project":null"#))
        XCTAssertEqual(ClientCommand.promptSearchCancel(searchId: "s-1").json, #"{"searchId":"s-1","type":"promptSearch.cancel"}"#)
    }

    func testNoHistoryPartsLeaveTheFeedAlone() {
        let e = CoreEntities(frame: CoreEntitiesTests.frame(entities: CoreEntitiesTests.parts(favorites: "[]")))!
        XCTAssertTrue(e.history.isEmpty)
        var s = MonitorState()
        s.apply(e)
        XCTAssertFalse(s.history.loaded)
    }
}
