import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureWorkspace

final class LogPaneLayoutTests: XCTestCase {
    func testLogPaneSurvivesSaveAndRestore() throws {
        var l = WorkspaceLayout()
        l.openShell(title: "sh", cwd: "/p")
        l.openTool(.log, title: "Log: p", cwd: "/p")
        let snap = l.snapshot(name: "n", now: Date(timeIntervalSince1970: 1))
        XCTAssertEqual(snap.groups.flatMap(\.tabs).map(\.kind), [.shell, .log])
        let decoded = try JSONDecoder().decode(SavedLayout.self, from: JSONEncoder().encode(snap))
        var other = WorkspaceLayout()
        other.restore(decoded) { _ in true }
        let log = try XCTUnwrap(other.allTabs.first { $0.source == .log })
        XCTAssertEqual(log.cwd, "/p")
        XCTAssertEqual(log.title, "Log: p")
        XCTAssertEqual(log.icon, .branch)
    }

    func testOldSavedLayoutWithoutLogStillDecodes() throws {
        let json = #"{"name":"old","savedAt":0,"groups":[{"weight":1,"activeIndex":0,"tabs":[{"kind":"changes","title":"Ch","cwd":"/p","mode":"terminal"}]}]}"#
        let saved = try JSONDecoder().decode(SavedLayout.self, from: Data(json.utf8))
        var l = WorkspaceLayout()
        l.restore(saved) { _ in true }
        XCTAssertEqual(l.allTabs.map(\.source), [.changes])
    }

    func testOpeningLogTwiceForSameProjectFocusesTheSameTab() {
        var l = WorkspaceLayout()
        let a = l.openTool(.log, title: "Log", cwd: "/p")
        l.openShell(title: "sh", cwd: "/p")
        let b = l.openTool(.log, title: "Log", cwd: "/p")
        XCTAssertEqual(a, b)
        XCTAssertEqual(l.allTabs.filter { $0.source == .log }.count, 1)
        XCTAssertEqual(l.focusedTab?.id, a)
        l.openTool(.log, title: "Log", cwd: "/q")
        XCTAssertEqual(l.allTabs.filter { $0.source == .log }.count, 2)
    }
}
