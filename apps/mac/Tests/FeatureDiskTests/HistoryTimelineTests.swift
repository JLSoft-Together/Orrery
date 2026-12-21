import XCTest
import OrreryBridge
@testable import FeatureDisk

final class HistoryTimelineTests: XCTestCase {
    private let utc = TimeZone(identifier: "UTC")!
    private let now = Format.date("2026-12-16T11:30:00Z")!

    private let json = #"""
    {"day":"2026-12-16","lanes":[
      {"id":"a","title":"Alpha","segments":[
        {"from":"2026-12-16T09:10:00Z","to":"2026-12-16T09:40:00Z","status":"working"},
        {"from":"2026-12-16T09:40:00Z","to":"2026-12-16T09:50:00Z","status":"waiting"},
        {"from":"2026-12-16T09:50:00Z","status":"idle"}]},
      {"id":"b","title":"Beta","segments":[
        {"from":"2026-12-16T08:20:00Z","to":"2026-12-16T08:30:00Z","status":"idle"}]},
      {"id":"c","title":"Empty","segments":[]}
    ]}
    """#

    func testLanesTotalsAndOrder() {
        let d = TimelineData.parse(json, now: now, titles: ["a": "Alpha live"], live: ["a"])
        XCTAssertEqual(d.lanes.map(\.id), ["b", "a"])
        let a = d.lanes.first { $0.id == "a" }!
        XCTAssertEqual(a.title, "Alpha live")
        XCTAssertEqual(a.total(.working), 30 * 60)
        XCTAssertEqual(a.total(.waiting), 10 * 60)
        XCTAssertEqual(a.total(.idle), 100 * 60)
        XCTAssertEqual(a.current, .idle)
        XCTAssertTrue(a.live)
        XCTAssertEqual(a.share(.working), 30.0 / 140.0, accuracy: 0.0001)
        XCTAssertEqual(d.lanes.first { $0.id == "b" }?.current, nil)
    }

    func testActiveRowsAndIdleOnly() {
        let d = TimelineData.parse(json, now: now)
        XCTAssertEqual(d.activeRows.map(\.id), ["a"])
        XCTAssertEqual(d.idleOnly.count, 1)
        XCTAssertEqual(d.idleOnly.idle, 10 * 60)
        XCTAssertEqual(d.overall[.working], 30 * 60)
    }

    func testSpanRoundsToHoursAndPicksTickStep() {
        let d = TimelineData.parse(json, now: now)
        let s = d.span!
        XCTAssertEqual(s.start, Format.date("2026-12-16T08:00:00Z"))
        XCTAssertEqual(s.end, Format.date("2026-12-16T12:00:00Z"))
        XCTAssertEqual(s.ticks.count, 5)
        XCTAssertEqual(s.ticks.first?.fraction, 0)
        XCTAssertEqual(s.ticks.last?.fraction, 1)
        XCTAssertEqual(s.fraction(Format.date("2026-12-16T10:00:00Z")!), 0.5, accuracy: 0.0001)
    }

    func testLongSpanWidensTheTickStep() {
        let wide = TimelineSpan.make(first: Format.date("2026-12-16T00:10:00Z")!, now: Format.date("2026-12-16T11:30:00Z")!)
        XCTAssertEqual(wide.ticks.count, 7)
        let day = TimelineSpan.make(first: Format.date("2026-12-15T22:10:00Z")!, now: Format.date("2026-12-16T11:30:00Z")!)
        XCTAssertEqual(day.ticks.count, 5)
    }

    func testNoDataIsEmptyNotInvented() {
        XCTAssertTrue(TimelineData.parse(nil, now: now).lanes.isEmpty)
        XCTAssertTrue(TimelineData.parse("not json", now: now).lanes.isEmpty)
        XCTAssertNil(TimelineData.parse(#"{"day":"x","lanes":[]}"#, now: now).span)
    }

    func testOpenSegmentRunsToNow() {
        let d = TimelineData.parse(json, now: now)
        let seg = d.lanes.first { $0.id == "a" }!.segments.last!
        XCTAssertTrue(seg.open)
        XCTAssertEqual(seg.to, now)
    }

    @MainActor
    func testModelDerivesTimelineAndLiveTitles() {
        let m = HistoryModel(timeZone: utc)
        var st = MonitorState()
        st.apply(MonitorWire.parse(#"{"events":[{"type":"timeline.data","payload":\#(json)}]}"#)!)
        let live = HistorySession(id: "a", title: "Alpha live", project: "p", status: .working, startedAt: "2026-12-16T09:10:00Z", endedAt: nil)
        m.update(sessions: [live], spans: [], feed: st.history, now: now)
        XCTAssertEqual(m.timeline.lanes.count, 2)
        XCTAssertEqual(m.timeline.lanes.first { $0.id == "a" }?.live, true)
        let rev = m.revision
        m.update(sessions: [live], spans: [], feed: st.history, now: now.addingTimeInterval(20))
        XCTAssertEqual(m.revision, rev)
    }
}
