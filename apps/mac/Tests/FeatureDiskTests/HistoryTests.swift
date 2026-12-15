import XCTest
import OrreryBridge
@testable import FeatureDisk

final class HistoryTests: XCTestCase {
    private let utc = TimeZone(identifier: "UTC")!

    func testHeatBucketsMondayFirstAndPeak() {
        let dates = ["2026-10-26T09:10:00Z", "2026-11-02T09:59:00Z", "2026-11-02T09:00:00Z", "2026-10-28T14:00:00Z"].compactMap { Format.date($0) }
        let g = HeatGrid.build(dates, timeZone: utc)
        XCTAssertEqual(g.rows[0][9], 3)
        XCTAssertEqual(g.rows[2][14], 1)
        XCTAssertEqual(g.total, 4)
        XCTAssertEqual(g.max, 3)
        XCTAssertEqual(g.peak?.weekday, 0)
        XCTAssertEqual(g.peak?.hour, 9)
        XCTAssertNil(HeatGrid.build([], timeZone: utc).peak)
    }

    func testHeatUsesTimeZone() {
        let d = Format.date("2026-10-26T20:30:00Z")!
        let g = HeatGrid.build([d], timeZone: TimeZone(secondsFromGMT: 7 * 3600)!)
        XCTAssertEqual(g.rows[1][3], 1)
        XCTAssertEqual(HeatGrid.build([d], timeZone: utc).rows[0][20], 1)
    }

    func testLevels() {
        XCTAssertEqual([0, 1, 3, 6, 10].map { HeatGrid.level($0, max: 10) }, [0, 1, 2, 3, 4])
        XCTAssertEqual(HeatGrid.level(5, max: 0), 0)
    }

    func testDeriveSessionsToolsHeat() {
        let sessions = [
            HistorySession(id: "a", title: "A", project: "orrery", status: .working, startedAt: "2026-12-14T09:00:00Z", endedAt: nil),
            HistorySession(id: "b", title: "B", project: "", status: .done, startedAt: "2026-12-15T09:00:00Z", endedAt: "2026-12-15T09:30:00Z"),
        ]
        let spans = [("Edit", ToolOutcome.ok), ("Edit", .error), ("Read", .ok)].map { HistorySpan(tool: $0.0, start: "2026-12-15T10:00:00Z", outcome: $0.1) }
        let now = Format.date("2026-12-15T10:00:00Z")!
        let d = HistoryData.derive(sessions: sessions, spans: spans, now: now, timeZone: utc)
        XCTAssertEqual(d.sessions.map(\.id), ["b", "a"])
        XCTAssertEqual(d.sessions[0].minutes, 30)
        XCTAssertFalse(d.sessions[0].live)
        XCTAssertTrue(d.sessions[1].live)
        XCTAssertEqual(d.tools.first, ToolStat(tool: "Edit", calls: 2, errors: 1))
        XCTAssertEqual(d.totalSessions, 2)
        XCTAssertEqual(d.totalCalls, 3)
        XCTAssertEqual(d.heat.total, 5)
    }

    @MainActor
    func testModelUpdateAndEmpty() {
        let m = HistoryModel(timeZone: utc)
        XCTAssertTrue(m.isEmpty)
        m.update(sessions: [HistorySession(id: "a", title: "A", project: "p", status: .idle, startedAt: nil, endedAt: nil)], spans: [])
        XCTAssertFalse(m.isEmpty)
        XCTAssertNil(m.data.sessions[0].minutes)
    }
}
