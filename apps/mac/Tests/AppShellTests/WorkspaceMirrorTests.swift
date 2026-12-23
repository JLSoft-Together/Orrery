import XCTest
import FeatureWorkspace
import OrreryBridge
@testable import Router

@MainActor
final class WorkspaceMirrorTests: XCTestCase {
    func decode(_ s: String) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: Data(s.utf8))) as? [String: Any] ?? [:]
    }

    func testSavedWorkspaceHasPanesTabsAndActiveInTheWebShape() throws {
        var l = WorkspaceLayout()
        l.openShell(title: "sh", cwd: "/w")
        l.openTool(.log, title: "Log", cwd: "/w")
        l.splitRight(title: "r", cwd: nil)
        let ids = l.allTabs.map(\.id)
        let facts = CorePaneFacts(paneKey: { "p-" + $0.id }, preset: { _ in "shell" }, parked: { $0.id == ids[0] })
        let json = decode(CoreContexts.json(CoreContexts.savedWorkspace(CoreContexts.rail(l, facts: facts))))
        let panes = try XCTUnwrap(json["panes"] as? [[String: Any]])
        XCTAssertEqual(panes.map { $0["key"] as? String }, ids.map { "p-" + $0 })
        XCTAssertEqual(panes[0]["kind"] as? String, "term")
        XCTAssertEqual(panes[0]["parked"] as? Bool, true)
        XCTAssertNil(panes[1]["parked"])
        XCTAssertEqual(panes[1]["kind"] as? String, "log")
        XCTAssertEqual(panes[1]["cwd"] as? String, "/w")
        let tabs = try XCTUnwrap(json["tabs"] as? [[String: Any]])
        XCTAssertEqual(tabs.count, 2)
        XCTAssertEqual(tabs[0]["key"] as? String, l.groups[0].id)
        XCTAssertEqual(tabs[0]["focus"] as? String, "p-" + ids[1])
        XCTAssertEqual(json["active"] as? String, "p-" + l.focusedTab!.id)
        XCTAssertEqual(l.focusedGroupId, l.groups[1].id)
    }

    func testParkedFlagReachesTheRailContextState() {
        var l = WorkspaceLayout()
        l.openShell(title: "sh", cwd: "/w")
        let facts = CorePaneFacts(paneKey: { $0.id }, preset: { _ in "shell" }, parked: { _ in true })
        XCTAssertEqual(CoreContexts.rail(l, facts: facts).panes.first?.state, "parked")
        XCTAssertEqual(CoreContexts.kind(.log), "log")
    }

    func testWriterCoalescesBurstsAndSkipsUnchanged() async {
        let w = WorkspaceMirrorWriter(delayMs: 20)
        var written: [String] = []
        w.write = { json in
            written.append(json)
            return true
        }
        w.submit("a")
        w.submit("b")
        w.submit("c")
        try? await Task.sleep(nanoseconds: 150_000_000)
        XCTAssertEqual(written, ["c"])
        w.submit("c")
        try? await Task.sleep(nanoseconds: 80_000_000)
        XCTAssertEqual(written, ["c"])
        w.submit("d")
        try? await Task.sleep(nanoseconds: 100_000_000)
        XCTAssertEqual(written, ["c", "d"])
    }

    func testWriterRetriesAfterAFailedWrite() async {
        let w = WorkspaceMirrorWriter(delayMs: 10)
        var ok = false
        var calls = 0
        w.write = { _ in
            calls += 1
            return ok
        }
        w.submit("x")
        try? await Task.sleep(nanoseconds: 80_000_000)
        XCTAssertEqual(calls, 1)
        ok = true
        w.submit("x")
        try? await Task.sleep(nanoseconds: 80_000_000)
        XCTAssertEqual(calls, 2)
        w.submit("x")
        try? await Task.sleep(nanoseconds: 60_000_000)
        XCTAssertEqual(calls, 2)
    }
}
