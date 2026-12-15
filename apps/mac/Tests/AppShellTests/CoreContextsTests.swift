import XCTest
import OrreryBridge
import FeatureWorkspace
import FeatureUsage
@testable import Router

@MainActor
final class CoreContextsTests: XCTestCase {
    func facts(_ hub: [String: String] = [:]) -> CorePaneFacts {
        CorePaneFacts(paneKey: { hub[$0.id] ?? $0.id }, preset: { tab in tab.session == nil ? "shell" : "claude" })
    }

    func layout() -> WorkspaceLayout {
        var l = WorkspaceLayout()
        l.openSession(SessionRef(id: "s1"), title: "Agent", cwd: "/w")
        l.openShell(title: "sh", cwd: "/w")
        l.splitRight(title: "right", cwd: nil)
        return l
    }

    func decode(_ json: String) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] ?? [:]
    }

    func testRailContextHasOneTabPerGroupAndAChainOfPanes() {
        let ctx = CoreContexts.rail(layout(), facts: facts())
        XCTAssertEqual(ctx.tabs.count, 2)
        XCTAssertEqual(ctx.panes.count, 3)
        XCTAssertEqual(ctx.panes.first?.terminalId, "s1")
        XCTAssertEqual(ctx.panes.first?.preset, "claude")
        XCTAssertNil(ctx.panes[1].terminalId)
        XCTAssertEqual(ctx.tabs[0].root, .split(.pane("t1"), .pane("t3")))
        XCTAssertEqual(ctx.tabs[1].root, .pane("t4"))
        XCTAssertEqual(ctx.activeKey, "t4")
    }

    func testHubIdsReplaceTabIdsAsPaneKeys() {
        let ctx = CoreContexts.rail(layout(), facts: facts(["t1": "hub-9"]))
        XCTAssertEqual(ctx.panes.first?.key, "hub-9")
        XCTAssertEqual(ctx.labels["hub-9"], "Agent")
        XCTAssertEqual(ctx.tabs[0].root, .split(.pane("hub-9"), .pane("t3")))
        XCTAssertEqual(ctx.tabs[0].focus, "t3")
    }

    func testRailJsonUsesTheCoreShape() {
        let json = decode(CoreContexts.json(CoreContexts.rail(layout(), facts: facts())))
        XCTAssertEqual(json["activeKey"] as? String, "t4")
        let tabs = json["tabs"] as? [[String: Any]]
        let root = tabs?.first?["root"] as? [String: Any]
        XCTAssertEqual(root?["dir"] as? String, "row")
        XCTAssertEqual(root?["ratio"] as? Double, 0.5)
        XCTAssertEqual((root?["a"] as? [String: Any])?["pane"] as? String, "t1")
        let panes = json["panes"] as? [[String: Any]]
        XCTAssertEqual(panes?.first?["kind"] as? String, "term")
        XCTAssertEqual(panes?.first?["terminalId"] as? String, "s1")
        XCTAssertEqual(panes?.first?["state"] as? String, "running")
        XCTAssertNil(panes?[1]["terminalId"])
    }

    func testToolPanesMapToTheirKind() {
        XCTAssertEqual(CoreContexts.kind(.changes), "changes")
        XCTAssertEqual(CoreContexts.kind(.files), "file")
        XCTAssertEqual(CoreContexts.kind(.shell), "term")
    }

    func testEmptyLayoutGivesAnEmptyContext() {
        let ctx = CoreContexts.rail(WorkspaceLayout(), facts: facts())
        XCTAssertTrue(ctx.tabs.isEmpty)
        XCTAssertNil(ctx.activeKey)
    }

    func testInboxContextSortsSnoozedIds() {
        XCTAssertEqual(CoreContexts.json(CoreContexts.inbox(snoozed: ["b", "a"])), #"{"snoozed":["a","b"]}"#)
    }

    func testUsageQueryMapsPeriodAndLocalDay() {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "Asia/Ho_Chi_Minh")!
        let now = Date(timeIntervalSince1970: 1_797_000_000)
        XCTAssertEqual(CoreContexts.usage(.today, now: now, calendar: cal).range, "today")
        XCTAssertEqual(CoreContexts.usage(.week, now: now, calendar: cal).range, "7d")
        XCTAssertEqual(CoreContexts.usage(.all, now: now, calendar: cal).range, "all")
        let q = CoreContexts.usage(.week, now: now, calendar: cal)
        XCTAssertEqual(q.today.count, 10)
        XCTAssertEqual(CoreContexts.json(q), #"{"range":"7d","today":"\#(q.today)"}"#)
    }
}
