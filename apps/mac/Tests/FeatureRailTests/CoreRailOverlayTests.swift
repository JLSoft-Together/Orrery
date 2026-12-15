import XCTest
import OrreryBridge
@testable import FeatureRail

final class CoreRailOverlayTests: XCTestCase {
    func item(_ key: String, pane: String, state: String, row: Bool = true) -> CoreRailItem {
        CoreRailItem(key: key, kind: row ? "row" : "group", paneKey: pane, tabKey: "t", agent: "claude", task: nil, state: state, count: 1, focused: false, isRow: row)
    }

    func tree() -> RailTree {
        let s1 = RailSessionNode(id: "a", title: "A", status: .idle, provider: .claude, model: nil, since: nil, agents: [])
        let s2 = RailSessionNode(id: "b", title: "B", status: .idle, provider: .claude, model: nil, since: nil, agents: [])
        let wt = RailWorktreeNode(id: "w", name: "main", path: "/w", linked: false, sessions: [s1, s2])
        let p = RailProjectNode(id: "p", name: "proj", worktrees: [wt])
        let m = RailMachineNode(id: MachineInfo.localId, name: "local", reach: .online, role: nil, projects: [p])
        return RailTree(machines: [m], waitingCount: 0, taskCount: 2)
    }

    func testStateMapping() {
        XCTAssertEqual(CoreRailOverlay.status(of: "failed"), .error)
        XCTAssertEqual(CoreRailOverlay.status(of: "asked"), .waiting)
        XCTAssertEqual(CoreRailOverlay.status(of: "subagents"), .working)
        XCTAssertEqual(CoreRailOverlay.status(of: "starting"), .working)
        XCTAssertEqual(CoreRailOverlay.status(of: "ended"), .done)
        XCTAssertEqual(CoreRailOverlay.status(of: "parked"), .stale)
        XCTAssertEqual(CoreRailOverlay.status(of: "idle"), .idle)
        XCTAssertEqual(CoreRailOverlay.status(of: "zzz"), .unknown)
        XCTAssertEqual(CoreRailOverlay.status(of: nil), .unknown)
    }

    func testFactsOnlyFromMappedRows() {
        let local = SessionRef(id: "a")
        let rows = [item("r1", pane: "p1", state: "asked"), item("r2", pane: "p2", state: "working"), item("g", pane: "p1", state: "idle", row: false)]
        var header = CoreHeader()
        header.needs = 3
        let f = CoreRailOverlay.facts(rows: rows, header: header, refOf: { $0 == "p1" ? local : nil })
        XCTAssertEqual(f?.status, [local: .waiting])
        XCTAssertEqual(f?.needs, 3)
        XCTAssertNil(CoreRailOverlay.facts(rows: [], header: nil, refOf: { _ in nil }))
    }

    func testApplyOverridesStatusAndWaitingOnly() {
        let base = tree()
        XCTAssertEqual(CoreRailOverlay.apply(base, facts: nil), base)
        let facts = CoreRailFacts(status: [SessionRef(id: "a"): .waiting], needs: 5)
        let out = CoreRailOverlay.apply(base, facts: facts)
        let sessions = out.machines[0].projects[0].worktrees[0].sessions
        XCTAssertEqual(sessions[0].status, .waiting)
        XCTAssertEqual(sessions[1].status, .idle)
        XCTAssertEqual(out.waitingCount, 5)
        XCTAssertEqual(out.taskCount, 2)
    }

    @MainActor
    func testModelKeepsLocalTreeWithoutCoreFacts() {
        let model = RailModel(defaults: UserDefaults(suiteName: UUID().uuidString)!, gitFiles: nil)
        model.setCore(CoreRailFacts(status: [:], needs: 4))
        XCTAssertEqual(model.tree.waitingCount, 4)
        model.setCore(nil)
        XCTAssertEqual(model.tree.waitingCount, 0)
    }
}
