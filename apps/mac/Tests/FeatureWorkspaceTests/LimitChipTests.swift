import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class LimitChipTests: XCTestCase {
    private let now = Format.date("2026-12-22T10:00:00Z")!

    func testResetTimeShowsOnlyWithRealFutureData() {
        XCTAssertNil(LimitReset.date(nil, now: now))
        XCTAssertNil(LimitReset.date("soon", now: now))
        XCTAssertNil(LimitReset.date("2026-12-22T09:59:00Z", now: now))
        XCTAssertNotNil(LimitReset.date("2026-12-22T09:59:50Z", now: now))
        XCTAssertNotNil(LimitReset.date("2026-12-22T12:00:00Z", now: now))
    }

    func testSessionDecodesTheLimitFromTheHost() throws {
        let hit = JSONValue.parse(#"{"id":"s","title":"t","status":"idle","limitHit":{"at":"x","resetsAt":"2026-12-22T12:00:00Z","window":"5h"}}"#)!
        XCTAssertEqual(hit.decode(TerminalSession.self)?.limitHit?.resetsAt, "2026-12-22T12:00:00Z")
        let bare = JSONValue.parse(#"{"id":"s","title":"t","status":"idle","limitHit":{"at":"x"}}"#)!
        XCTAssertNil(bare.decode(TerminalSession.self)?.limitHit?.resetsAt)
    }

    func testChipPinsOnlyWhenTheResetIsKnown() {
        let tab = PaneTab(id: "t1", source: .session(SessionRef(id: "s")), title: "a", cwd: "/w")
        var info = PaneHeaderInfo(machine: "m", project: "p", branch: nil, status: .idle)
        XCTAssertFalse(PaneHeadPlan.make(tab: tab, info: info, focusMode: false, zoomHidden: 0, queueCount: 0).pinned.contains(.limit))
        info.limitResetsAt = "2026-12-22T12:00:00Z"
        XCTAssertTrue(PaneHeadPlan.make(tab: tab, info: info, focusMode: false, zoomHidden: 0, queueCount: 0).pinned.contains(.limit))
    }
}
