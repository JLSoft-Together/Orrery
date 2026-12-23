import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class WorkspaceLayoutTests: XCTestCase {
    func testOpenSessionReusesTab() {
        var l = WorkspaceLayout()
        let a = l.openSession("s1", title: "One", cwd: "/tmp")
        l.openShell(title: "zsh", cwd: nil)
        let again = l.openSession("s1", title: "One", cwd: "/tmp")
        XCTAssertEqual(a, again)
        XCTAssertEqual(l.allTabs.count, 2)
        XCTAssertEqual(l.focusedTab?.id, a)
        XCTAssertEqual(l.focusedTab?.mode, .terminal)
    }

    func testToggleOnlyForSessions() {
        var l = WorkspaceLayout()
        let s = l.openSession("s1", title: "One", cwd: nil)
        l.toggleMode()
        XCTAssertEqual(l.focusedTab?.mode, .chat)
        l.toggleMode(s)
        XCTAssertEqual(l.focusedTab?.mode, .terminal)
        l.openShell(title: "zsh", cwd: nil)
        l.toggleMode()
        XCTAssertEqual(l.focusedTab?.mode, .terminal)
    }

    func testSplitCloseAndWeights() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        let right = l.splitRight(title: "b", cwd: nil)
        XCTAssertEqual(l.groups.count, 2)
        XCTAssertEqual(l.tree?.geom?.panes.map(\.w), [0.5, 0.5])
        l.setRatio(0.99, at: "")
        XCTAssertEqual(l.tree?.geom?.panes.first?.w ?? 0, 0.85, accuracy: 0.0001)
        l.close(right!)
        XCTAssertEqual(l.groups.count, 1)
        XCTAssertEqual(l.tree?.leaves, [l.groups[0].id])
    }

    func testSplitLimitAndCloseLastTabKeepsOneGroup() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        for _ in 0..<20 { l.splitRight(title: "x", cwd: nil) }
        XCTAssertEqual(l.groups.count, WorkspaceLayout.defaultMax)
        for tab in l.allTabs { l.close(tab.id) }
        XCTAssertEqual(l.groups.count, 1)
        XCTAssertTrue(l.isEmpty)
    }

    func testLoweringTheLimitKeepsOpenPanes() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        for _ in 0..<7 { l.splitRight(title: "x", cwd: nil) }
        l.maxGroups = 4
        XCTAssertEqual(l.groups.count, 8)
        XCTAssertNil(l.splitRight(title: "x", cwd: nil))
        let saved = l.snapshot(name: "n")
        l.restore(saved) { _ in true }
        XCTAssertEqual(l.groups.count, 8)
        XCTAssertEqual(l.maxGroups, 4)
        l.maxGroups = 16
        for _ in 0..<20 { l.splitRight(title: "x", cwd: nil) }
        XCTAssertEqual(l.groups.count, WorkspaceLayout.hardMax)
        XCTAssertEqual(l.tree?.geom?.panes.count, WorkspaceLayout.hardMax)
    }

    func testChatTimelineFromActivity() {
        let snap = SampleData.snapshot()
        let state = MonitorState(snapshot: snap)
        let items = ChatTimeline.build(session: state.terminals["t1"], agents: state.agents(of: "t1"), activity: state.activity(of: "t1"))
        XCTAssertEqual(items.first?.kind, .prompt("Fix rail fold state"))
        XCTAssertTrue(items.contains { if case .tool("Edit", _, _) = $0.kind { return true } else { return false } })
        let waiting = ChatTimeline.build(session: state.terminals["t2"], agents: [], activity: [])
        XCTAssertEqual(waiting.last?.kind, .needsYou("permission prompt"))
        XCTAssertTrue(ChatTimeline.build(session: nil, agents: [], activity: []).isEmpty)
    }
}

final class ChatMergeTests: XCTestCase {
    func testConsecutiveBareToolsMerge() {
        let acts = ["Bash", "Glob", "Write"].enumerated().map { ActivityEvent(id: "\($0.offset)", at: "", kind: "tool.started", terminalId: "x", data: ActivityData(tool: $0.element)) }
        let items = ChatTimeline.build(session: nil, agents: [], activity: acts)
        XCTAssertEqual(items.map(\.kind), [.tools(["Bash", "Glob", "Write"])])
    }

    func testEqualize() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        l.splitRight(title: "b", cwd: nil)
        l.setRatio(0.3, at: "")
        l.equalize()
        XCTAssertEqual(l.tree?.geom?.panes.map(\.w), [0.5, 0.5])
    }
}
