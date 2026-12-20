import XCTest
import OrreryBridge
@testable import FeatureWorkspace

@MainActor
final class P513TabFlowTests: XCTestCase {
    func testTabNameCleanTrimsCollapsesAndCaps() {
        XCTAssertNil(TabName.clean("   \n "))
        XCTAssertEqual(TabName.clean("  api   server \n x "), "api server x")
        XCTAssertEqual(TabName.clean(String(repeating: "a", count: 90))?.count, TabName.maxLength)
    }

    func testRenameKeepsNameAcrossRetitle() {
        var l = WorkspaceLayout()
        let id = l.openSession("s1", title: "One", cwd: nil)
        XCTAssertTrue(l.renameTab(id, to: "  mine "))
        XCTAssertEqual(l.allTabs.first?.title, "mine")
        l.retitle(session: SessionRef(id: "s1"), title: "Other")
        XCTAssertEqual(l.allTabs.first?.title, "mine")
        XCTAssertFalse(l.renameTab(id, to: "   "))
        XCTAssertFalse(l.renameTab("missing", to: "x"))
        XCTAssertEqual(l.allTabs.first?.title, "mine")
    }

    func testSiblingsAndGroupOf() {
        var l = WorkspaceLayout()
        let a = l.openShell(title: "a", cwd: nil)
        let b = l.openShell(title: "b", cwd: nil)
        XCTAssertEqual(l.siblingIds(of: a), [b])
        XCTAssertEqual(l.group(of: b)?.tabs.count, 2)
        XCTAssertEqual(l.siblingIds(of: "none"), [])
    }

    func testMenuPlanSingleActiveTab() {
        let plan = TabMenuPlan.make(TabMenuContext(active: true, siblings: 0, otherGroups: [], canZoom: false, zoomed: false, dimOn: false))
        XCTAssertEqual(plan.map(\.action), [.rename, .moveNone, .close])
        XCTAssertTrue(plan[1].disabled)
        XCTAssertTrue(plan[2].separatorBefore)
    }

    func testMenuPlanFull() {
        let c = TabMenuContext(active: false, siblings: 2, otherGroups: ["g2", "g3"], canZoom: true, zoomed: true, dimOn: true)
        XCTAssertEqual(
            TabMenuPlan.make(c).map(\.action),
            [.open, .rename, .move(group: "g2"), .move(group: "g3"), .unzoom, .undim, .close, .closeOthers]
        )
    }

    func testMenuPlanCapsMoveTargets() {
        let groups = (1...9).map { "g\($0)" }
        let c = TabMenuContext(active: true, siblings: 0, otherGroups: groups, canZoom: false, zoomed: false, dimOn: false)
        XCTAssertEqual(TabMenuPlan.make(c).filter { if case .move = $0.action { true } else { false } }.count, TabMenuPlan.maxMoveTargets)
    }

    func testModelContextAndMoveIntoOtherGroup() {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "p513-\(UUID().uuidString)")!)
        let a = m.layout.openShell(title: "a", cwd: nil)
        _ = m.layout.openShell(title: "b", cwd: nil)
        _ = m.layout.splitRight(title: "c", cwd: nil)
        let ctx = m.tabMenuContext(tabId: a)
        XCTAssertEqual(ctx?.siblings, 1)
        XCTAssertEqual(ctx?.otherGroups.count, 1)
        XCTAssertEqual(ctx?.canZoom, m.canZoom)
        let target = m.layout.groups.last!.id
        XCTAssertTrue(m.layout.moveTab(a, onto: target, zone: "center"))
        XCTAssertEqual(m.layout.group(of: a)?.id, target)
        XCTAssertNil(m.tabMenuContext(tabId: "none"))
    }

    func testCloseFlowPlans() {
        let tabs = [
            PaneTab(id: "t1", source: .session(SessionRef(id: "s1")), title: "busy", cwd: nil),
            PaneTab(id: "t2", source: .session(SessionRef(id: "s2")), title: "idle", cwd: nil),
            PaneTab(id: "t3", source: .shell, title: "zsh", cwd: nil),
        ]
        let status: (PaneTab) -> SessionStatus? = { $0.id == "t1" ? .working : $0.id == "t2" ? .idle : nil }
        XCTAssertEqual(CloseFlow.plan(ids: ["t2", "t3"], tabs: tabs, status: status), .remove(["t2", "t3"]))
        XCTAssertEqual(CloseFlow.plan(ids: ["t1", "t2"], tabs: tabs, status: status), .ask(ids: ["t1", "t2"], busy: ["t1"]))
        XCTAssertEqual(CloseFlow.plan(ids: ["gone"], tabs: tabs, status: status), .nothing)
        XCTAssertEqual(CloseFlow.plan(ids: [], tabs: tabs, status: status), .nothing)
    }

    func testCloseListingCapsRows() {
        let titles = (1...8).map { "t\($0)" }
        let text = CloseFlow.listing(titles)
        XCTAssertEqual(text.split(separator: "\n").count, CloseFlow.listMax + 1)
        XCTAssertTrue(text.hasSuffix("+3"))
        XCTAssertEqual(CloseFlow.listing(["a", "b"]), "a\nb")
    }

    func testAgentChoiceResolveAndOrder() {
        let tabs = [
            PaneTab(id: "t1", source: .session(SessionRef(id: "s1")), title: "one", cwd: nil),
            PaneTab(id: "t2", source: .session(SessionRef(id: "s2")), title: "two", cwd: nil),
            PaneTab(id: "t3", source: .shell, title: "zsh", cwd: nil),
        ]
        let list = AgentChoice.candidates(tabs: tabs, mru: ["t2", "t1"], status: { _ in .idle }, subtitle: { $0.title })
        XCTAssertEqual(list.map(\.id), ["t2", "t1"])
        XCTAssertEqual(AgentChoice.resolve([]), .none)
        XCTAssertEqual(AgentChoice.resolve([list[0]]), .single("t2"))
        XCTAssertEqual(AgentChoice.resolve(list), .choose(list))
    }

    func testChooseAgentSingleSkipsDialogAndManyOpensIt() {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "p513-\(UUID().uuidString)")!)
        var picked: String?
        let a = AgentCandidate(id: "a", title: "A", subtitle: "", status: nil)
        let b = AgentCandidate(id: "b", title: "B", subtitle: "", status: nil)
        m.chooseAgent(candidates: [a]) { picked = $0 }
        XCTAssertEqual(picked, "a")
        XCTAssertNil(m.agentChoice)
        picked = nil
        m.chooseAgent(candidates: [a, b]) { picked = $0 }
        XCTAssertNil(picked)
        XCTAssertEqual(m.agentChoice?.candidates.count, 2)
        m.agentChoice?.pick("b")
        XCTAssertEqual(picked, "b")
        m.chooseAgent(candidates: []) { picked = $0 }
    }
}
