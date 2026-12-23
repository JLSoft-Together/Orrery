import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureWorkspace

@MainActor
final class PaneHeadTests: XCTestCase {
    private let ref = SessionRef(machine: "local", id: "s1")

    private func info(status: SessionStatus? = .working, changes: Int? = 3, clash: [ClashFile] = []) -> PaneHeaderInfo {
        var i = PaneHeaderInfo(machine: "Local", project: "orrery", branch: "main", status: status, changes: changes)
        i.clash = clash
        return i
    }

    func testOrcaMetrics() {
        XCTAssertEqual(Dim.PaneHead.height, 24)
        XCTAssertEqual(Dim.PaneHead.text, 11)
        XCTAssertEqual(TypeStyle.caption.spec.size, Dim.PaneHead.text)
        XCTAssertEqual(TypeStyle.captionStrong.spec.size, Dim.PaneHead.text)
    }

    func testSessionHeadKeepsEveryOldAction() {
        let tab = PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w/orrery")
        let plan = PaneHeadPlan.make(tab: tab, info: info(), focusMode: true, zoomHidden: 2, queueCount: 0)
        XCTAssertEqual(plan.pinned, [.status, .changes, .focus, .zoom, .mode])
        XCTAssertEqual(plan.hover, [.queue, .openFiles, .openChanges, .openLog, .menu])
        XCTAssertEqual(Set(plan.all), Set(PaneHeadSlot.allCases).subtracting([.limit, .clash, .mcp, .adopt]))
    }

    func testMcpMissingPinsLabelAndOffersReloadInMenu() {
        let tab = PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w")
        var i = info(status: .idle, changes: nil)
        let plain = PaneHeadPlan.make(tab: tab, info: i, focusMode: false, zoomHidden: 0, queueCount: 0)
        XCTAssertFalse(plain.pinned.contains(.mcp))
        XCTAssertFalse(plain.more.contains(.reloadMcp))
        i.mcpMissing = true
        let plan = PaneHeadPlan.make(tab: tab, info: i, focusMode: false, zoomHidden: 0, queueCount: 0)
        XCTAssertEqual(plan.pinned, [.status, .mcp, .mode])
        XCTAssertEqual(plan.more, [.queue, .reloadMcp])

        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.head.\(UUID().uuidString)")!)
        m.layout.openShell(title: "sh", cwd: "/w")
        var reloaded: [String] = []
        var hooks = WorkspaceHooks(
            header: { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: .idle) }, tabStatus: { _ in nil },
            newShell: {}, splitRight: {}, closeTab: { _ in }, openTool: { _, _ in }
        )
        hooks.reloadMcp = { reloaded.append($0.id) }
        let entries = PaneHeadMenu.entries(tab: m.layout.allTabs[0], model: m, hooks: hooks, more: plan.more)
        let entry = entries.first { $0.id == "more.reloadMcp" }
        XCTAssertEqual(entry?.disabled, false)
        entry?.run()
        XCTAssertEqual(reloaded, [m.layout.allTabs[0].id])
        hooks.header = { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: .working) }
        let busy = PaneHeadMenu.entries(tab: m.layout.allTabs[0], model: m, hooks: hooks, more: [.reloadMcp])
        XCTAssertEqual(busy.first?.disabled, true)
        XCTAssertEqual(busy.first?.help, L.s("ws.mcp.reload.help.busy"))
        for status in [SessionStatus.waiting, .unknown] {
            hooks.header = { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: status) }
            XCTAssertEqual(PaneHeadMenu.entries(tab: m.layout.allTabs[0], model: m, hooks: hooks, more: [.reloadMcp]).first?.disabled, true)
        }
        for status in [SessionStatus.done, .stale, .error] {
            hooks.header = { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: status) }
            XCTAssertEqual(PaneHeadMenu.entries(tab: m.layout.allTabs[0], model: m, hooks: hooks, more: [.reloadMcp]).first?.disabled, false)
        }
        hooks.header = { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: .idle) }
        hooks.ownsPane = { _ in false }
        let attached = PaneHeadMenu.entries(tab: m.layout.allTabs[0], model: m, hooks: hooks, more: [.reloadMcp])
        XCTAssertEqual(attached.first?.disabled, true)
        XCTAssertEqual(attached.first?.help, L.s("ws.mcp.reload.help.attached"))
    }

    func testPinnedStateStaysVisibleAndHoverNeedsFocusOrHover() {
        let tab = PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w")
        let plan = PaneHeadPlan.make(tab: tab, info: info(), focusMode: false, zoomHidden: 0, queueCount: 2)
        XCTAssertTrue(plan.pinned.contains(.queue))
        XCTAssertFalse(plan.hover.contains(.queue))
        XCTAssertTrue(plan.pinned.contains(.status))
        XCTAssertTrue(PaneHeadPlan.showsHover(focused: true, hovering: false))
        XCTAssertTrue(PaneHeadPlan.showsHover(focused: false, hovering: true))
        XCTAssertFalse(PaneHeadPlan.showsHover(focused: false, hovering: false))
    }

    func testToolPaneHeadIsJustStatusFreeWithMenu() {
        let tab = PaneTab(id: "t2", source: .changes, title: "Changes", cwd: "/w")
        let plan = PaneHeadPlan.make(tab: tab, info: info(status: nil, changes: nil), focusMode: false, zoomHidden: 0, queueCount: 0)
        XCTAssertEqual(plan.pinned, [])
        XCTAssertEqual(plan.hover, [.menu])
    }

    func testMenuStillHoldsToolsLayoutAndFocusEntries() {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.head.\(UUID().uuidString)")!)
        m.layout.openShell(title: "sh", cwd: "/w")
        let tab = m.layout.allTabs[0]
        var opened: [PaneSource] = []
        let hooks = WorkspaceHooks(
            header: { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: nil) }, tabStatus: { _ in nil },
            newShell: {}, splitRight: {}, closeTab: { _ in }, openTool: { s, _ in opened.append(s) }
        )
        let entries = PaneHeadMenu.entries(tab: tab, model: m, hooks: hooks)
        let ids = entries.map(\.id)
        for id in ["files", "changes", "gitLog", "reopen", "layouts", "overview", "focus"] { XCTAssertTrue(ids.contains(id), id) }
        entries.first { $0.id == "gitLog" }?.run()
        XCTAssertEqual(opened, [.log])
    }

    func testNarrowHeadMovesModeIntoMoreMenuFromCore() {
        let tab = PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w")
        let wide = PaneHeadPlan.make(tab: tab, info: info(), focusMode: false, zoomHidden: 0, queueCount: 0, width: 480)
        XCTAssertTrue(wide.pinned.contains(.mode))
        XCTAssertEqual(wide.more, [.queue])
        let narrow = PaneHeadPlan.make(tab: tab, info: info(), focusMode: false, zoomHidden: 0, queueCount: 0, width: 150)
        XCTAssertFalse(narrow.pinned.contains(.mode))
        XCTAssertEqual(narrow.more, [.mode, .queue])
        let shell = PaneHeadPlan.make(tab: PaneTab(id: "t3", source: .shell, title: "sh", cwd: "/w"), info: info(), focusMode: false, zoomHidden: 0, queueCount: 0, width: 150)
        XCTAssertEqual(shell.more, [])
        XCTAssertEqual(HeadActions.plan(agent: true, chat: true, width: 210).pinned, [.chat])
    }

    func testMoreEntriesLeadTheMenu() {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.head.\(UUID().uuidString)")!)
        m.layout.openShell(title: "sh", cwd: "/w")
        let tab = m.layout.allTabs[0]
        var queued = 0
        var hooks = WorkspaceHooks(
            header: { _ in PaneHeaderInfo(machine: "L", project: nil, branch: nil, status: nil) }, tabStatus: { _ in nil },
            newShell: {}, splitRight: {}, closeTab: { _ in }, openTool: { _, _ in }
        )
        hooks.queue = { _ in queued += 1 }
        let entries = PaneHeadMenu.entries(tab: tab, model: m, hooks: hooks, more: [.mode, .queue])
        XCTAssertEqual(Array(entries.prefix(2).map(\.id)), ["more.mode", "more.queue"])
        XCTAssertTrue(entries[2].separatorBefore)
        entries[1].run()
        XCTAssertEqual(queued, 1)
    }
}
