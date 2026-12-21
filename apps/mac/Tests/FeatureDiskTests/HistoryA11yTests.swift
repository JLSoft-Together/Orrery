import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

final class HistoryA11yTests: XCTestCase {
    func testRecentRowSpeaksStatusAsText() {
        let r = HistoryRow(id: "a", title: "Fix login", project: "app", status: .waiting, started: nil, minutes: 12, live: false, cwd: nil, sessionId: nil)
        let label = HistoryA11y.recentLabel(r)
        XCTAssertTrue(label.hasPrefix(L.s(SessionStatus.waiting.labelKey)))
        XCTAssertTrue(label.contains("Fix login"))
        XCTAssertTrue(label.contains(L.f("history.minutes", 12)))
    }

    func testToolValueHasCallsAndErrors() {
        let v = HistoryA11y.toolValue(ToolStat(tool: "Bash", calls: 7, errors: 2, errorRate: 0.28, bar: nil))
        XCTAssertEqual(v, L.f("history.tools.row", 7, 2))
        XCTAssertTrue(v.contains("7") && v.contains("2"))
    }

    func testHitLabelHasContextForRepeatedButtons() {
        let h = PromptHit(sessionId: "s", cwd: "/w/app", lastAt: "2026-12-16T10:00:00Z", gitBranch: "main", matches: 3, snippets: [])
        let label = HistoryA11y.hitLabel(h, title: "app")
        XCTAssertTrue(label.contains("/w/app"))
        XCTAssertTrue(label.contains("main"))
        XCTAssertTrue(label.contains(L.f("history.ps.matches", 3)))
        XCTAssertTrue(L.f("history.resume.for", "app").contains("app"))
        XCTAssertTrue(L.f("history.open.for", "app").contains("app"))
        XCTAssertTrue(L.f("history.ps.copyFor", "app").contains("app"))
    }
}
