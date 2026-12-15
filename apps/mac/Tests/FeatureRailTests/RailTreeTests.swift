import XCTest
import OrreryBridge
@testable import FeatureRail

final class RailTreeTests: XCTestCase {
    func tree() -> RailTree {
        RailTree.build(MonitorState(snapshot: SampleData.snapshot()), machine: "Local Mac", online: true, noBranch: "-")
    }

    func testGroupsMachineProjectBranchSession() {
        let t = tree()
        XCTAssertEqual(t.machines.count, 1)
        let projects = t.machines[0].projects
        XCTAssertEqual(projects.map(\.name), ["api-server", "orrery", "photo-app"])
        let orrery = projects[1]
        XCTAssertEqual(orrery.branches.map(\.name), ["feat/native-ui", "master"])
        XCTAssertEqual(orrery.branches[0].sessions.map(\.id), ["t1", "t2"])
        XCTAssertEqual(t.waitingCount, 2)
        XCTAssertEqual(t.taskCount, 2)
        XCTAssertEqual(t.machines[0].sessionCount, 6)
    }

    func testAgentHierarchyAndModel() {
        let s = tree().machines[0].projects[1].branches[0].sessions[0]
        XCTAssertEqual(s.model, "opus")
        XCTAssertEqual(s.agents.count, 2)
        XCTAssertEqual(s.agents.first?.name, "Map rail prefs")
    }

    func testNestedSubagents() {
        let agents = [
            Agent(id: "x", parentId: "main", terminalId: "t", role: .subagent, status: .working),
            Agent(id: "y", parentId: "x", terminalId: "t", role: .subagent, status: .done),
        ]
        let nodes = RailTree.hierarchy(agents, mainId: "main")
        XCTAssertEqual(nodes.map(\.id), ["x"])
        XCTAssertEqual(nodes[0].children.map(\.id), ["y"])
    }

    func testFlattenRespectsFold() {
        let t = tree()
        let all = RailFlatten.rows(t, collapsed: [])
        XCTAssertEqual(all.first?.title, "Local Mac")
        XCTAssertTrue(all.contains { $0.id == "s:t1" })
        XCTAssertFalse(all.contains { $0.id == "a:t1:a1" })
        let opened = RailFlatten.rows(t, collapsed: [RailFlatten.foldKey("s:t1")])
        XCTAssertTrue(opened.contains { $0.id == "a:t1:a1" })
        XCTAssertEqual(opened.first { $0.id == "s:t1" }?.expanded, true)
        let folded = RailFlatten.rows(t, collapsed: ["p:/Users/dev/work/orrery"])
        XCTAssertFalse(folded.contains { $0.id == "s:t1" })
        XCTAssertTrue(folded.contains { $0.id == "s:t4" })
        let machineFolded = RailFlatten.rows(t, collapsed: ["m:local"])
        XCTAssertEqual(machineFolded.count, 1)
    }

    @MainActor
    func testModelPersistsFold() {
        let defaults = UserDefaults(suiteName: "rail-test-\(UUID().uuidString)")!
        let m = RailModel(defaults: defaults)
        m.update(MonitorState(snapshot: SampleData.snapshot()), machine: "Local Mac", online: true, noBranch: "-")
        let before = m.rows.count
        m.toggle("p:/Users/dev/work/orrery")
        XCTAssertLessThan(m.rows.count, before)
        XCTAssertEqual(RailModel(defaults: defaults).collapsed, ["p:/Users/dev/work/orrery"])
    }
}
