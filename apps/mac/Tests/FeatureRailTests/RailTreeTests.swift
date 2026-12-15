import XCTest
import OrreryBridge
@testable import FeatureRail

final class RailTreeTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)

    func inputs(peers: Bool = false) -> [RailMachineInput] {
        var out = [RailMachineInput(info: Self.local, state: MonitorState(snapshot: SampleData.snapshot()))]
        if peers { out += SampleData.peers().map { RailMachineInput(info: $0.info, state: $0.state) } }
        return out
    }

    func tree(peers: Bool = false) -> RailTree {
        RailTree.build(inputs(peers: peers), noBranch: "-")
    }

    func testGroupsMachineProjectWorktreeSession() {
        let t = tree()
        XCTAssertEqual(t.machines.count, 1)
        let projects = t.machines[0].projects
        XCTAssertEqual(projects.map(\.name), ["orrery"])
        let wts = projects[0].worktrees
        XCTAssertEqual(wts.map(\.name), ["feat/native-ui", "fix/palette-keys", "release-notes"])
        XCTAssertEqual(wts.map(\.linked), [false, true, true])
        XCTAssertEqual(wts[0].sessions.map(\.id), ["t1", "t2"])
        XCTAssertEqual(t.waitingCount, 1)
        XCTAssertEqual(t.taskCount, 1)
        XCTAssertEqual(t.machines[0].sessionCount, 4)
    }

    func testRemoteMachinesWithRole() {
        let t = tree(peers: true)
        XCTAssertEqual(t.machines.map(\.name), ["Local Mac", "mac-mini", "win-pc"])
        XCTAssertEqual(t.machines[1].role, .full)
        XCTAssertEqual(t.machines[2].reach, .offline)
        XCTAssertEqual(t.machines[1].projects.map(\.name), ["api-server", "landing", "photo-app"])
        XCTAssertEqual(t.waitingCount, 2)
        let rows = RailFlatten.rows(t, collapsed: [])
        let mini = rows.first { $0.id == "m:mac-mini" }
        XCTAssertEqual(mini?.kind, .machine(reach: .online, count: 4, role: .full, local: false))
        XCTAssertTrue(rows.contains { $0.id == "s:mac-mini|r4" && $0.session == SessionRef(machine: "mac-mini", id: "r4") })
        XCTAssertEqual(rows.first { $0.id == "m:win-pc" }?.expanded, false)
        XCTAssertFalse(rows.contains { $0.id == "s:win-pc|w1" })
        let opened = RailFlatten.rows(t, collapsed: [RailFlatten.openKey("m:win-pc")])
        XCTAssertTrue(opened.contains { $0.id == "s:win-pc|w1" })
    }

    func testAgentHierarchyAndModel() {
        let s = tree().machines[0].projects[0].worktrees[0].sessions[0]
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
        let opened = RailFlatten.rows(t, collapsed: [RailFlatten.openKey("s:t1")])
        XCTAssertTrue(opened.contains { $0.id == "a:t1:a1" })
        XCTAssertEqual(opened.first { $0.id == "s:t1" }?.expanded, true)
        let folded = RailFlatten.rows(t, collapsed: ["w:/Users/dev/work/orrery#feat/native-ui"])
        XCTAssertFalse(folded.contains { $0.id == "s:t1" })
        XCTAssertTrue(folded.contains { $0.id == "s:t7" })
        let machineFolded = RailFlatten.rows(t, collapsed: ["m:local"])
        XCTAssertEqual(machineFolded.count, 1)
    }

    @MainActor
    func testModelPersistsFold() {
        let defaults = UserDefaults(suiteName: "rail-test-\(UUID().uuidString)")!
        let m = RailModel(defaults: defaults, gitFiles: nil)
        m.update(inputs(peers: true), noBranch: "-")
        let before = m.rows.count
        m.toggle("p:/Users/dev/work/orrery")
        XCTAssertLessThan(m.rows.count, before)
        m.toggle("m:win-pc")
        XCTAssertEqual(RailModel(defaults: defaults, gitFiles: nil).collapsed, ["open:m:win-pc", "p:/Users/dev/work/orrery"])
    }

    func testSessionRowsExposeModelForCollapsibleTag() {
        let rows = RailFlatten.rows(tree(), collapsed: [RailFlatten.openKey("s:t1")])
        let session = rows.first { $0.id.hasSuffix("t1") && $0.isSession }
        XCTAssertNotNil(session?.model)
        XCTAssertNil(rows.first { if case .project = $0.kind { return true }; return false }?.model)
        XCTAssertEqual(rows.map(\.depth).max(), 4)
    }

    func testGitWorktreeListWinsOverPathRules() {
        var table = WorktreeTable()
        table.merge(WorktreeTable.entries(from: [GitWorktree(path: "/w/app"), GitWorktree(path: "/scratch/app-hotfix", branch: "hotfix")]))
        let info = WorktreeResolver.resolve("/scratch/app-hotfix/src", fallback: "x", table: table)
        XCTAssertEqual(info.projectKey, "/w/app")
        XCTAssertEqual(info.projectName, "app")
        XCTAssertEqual(info.path, "/scratch/app-hotfix")
        XCTAssertTrue(info.linked)
        let snap = MonitorSnapshot(terminals: [
            TerminalSession(id: "a", title: "A", cwd: "/w/app", status: .idle, gitBranch: "main"),
            TerminalSession(id: "b", title: "B", cwd: "/scratch/app-hotfix/src", status: .working, gitBranch: "hotfix"),
        ], agents: [])
        let t = RailTree.build([RailMachineInput(info: RailTreeTests.local, state: MonitorState(snapshot: snap))], noBranch: "-", worktrees: table)
        XCTAssertEqual(t.machines[0].projects.count, 1)
        XCTAssertEqual(t.machines[0].projects[0].worktrees.map(\.linked), [false, true])
        let plain = RailTree.build([RailMachineInput(info: RailTreeTests.local, state: MonitorState(snapshot: snap))], noBranch: "-")
        XCTAssertEqual(plain.machines[0].projects.count, 2)
    }
}

final class WorktreeResolverTests: XCTestCase {
    func testMainCheckout() {
        let w = WorktreeResolver.resolve("/Users/dev/work/orrery", fallback: "x")
        XCTAssertEqual(w, WorktreeInfo(projectKey: "/Users/dev/work/orrery", projectName: "orrery", path: "/Users/dev/work/orrery", linked: false))
    }

    func testOrreryWorktreeDir() {
        let w = WorktreeResolver.resolve("/Users/dev/work/orrery-wt/fix/palette", fallback: "x")
        XCTAssertEqual(w.projectKey, "/Users/dev/work/orrery")
        XCTAssertEqual(w.projectName, "orrery")
        XCTAssertTrue(w.linked)
    }

    func testClaudeAndCodexWorktrees() {
        let c = WorktreeResolver.resolve("/Users/dev/work/orrery/.claude/worktrees/inbox", fallback: "x")
        XCTAssertEqual(c.projectKey, "/Users/dev/work/orrery")
        XCTAssertTrue(c.linked)
        let x = WorktreeResolver.resolve("/Users/dev/.codex/worktrees/ab12/orrery", fallback: "x")
        XCTAssertEqual(x.projectKey, "codex:orrery")
        XCTAssertEqual(x.projectName, "orrery")
    }

    func testWindowsPathAndEmpty() {
        let w = WorktreeResolver.resolve("C:\\work\\docs", fallback: "x")
        XCTAssertEqual(w.projectName, "docs")
        XCTAssertFalse(w.linked)
        XCTAssertEqual(WorktreeResolver.resolve(nil, fallback: "Shell").projectName, "Shell")
    }

    func testGitFilePointsToMainCheckout() {
        XCTAssertEqual(WorktreeResolver.mainCheckout(fromGitFile: "gitdir: /Users/dev/work/app/.git/worktrees/feat\n"), "/Users/dev/work/app")
        XCTAssertNil(WorktreeResolver.mainCheckout(fromGitFile: "nonsense"))
        let w = WorktreeResolver.resolve("/tmp/elsewhere", fallback: "x") { _ in "gitdir: /Users/dev/work/app/.git/worktrees/feat" }
        XCTAssertEqual(w.projectKey, "/Users/dev/work/app")
        XCTAssertTrue(w.linked)
    }

    func testCodexWorktreeMergesIntoKnownProject() {
        let snap = MonitorSnapshot(terminals: [
            TerminalSession(id: "a", title: "A", cwd: "/w/orrery", status: .idle, gitBranch: "main"),
            TerminalSession(id: "b", title: "B", cwd: "/h/.codex/worktrees/ff/orrery", status: .idle, gitBranch: "codex/x"),
        ], agents: [])
        let t = RailTree.build([RailMachineInput(info: RailTreeTests.local, state: MonitorState(snapshot: snap))], noBranch: "-")
        XCTAssertEqual(t.machines[0].projects.count, 1)
        XCTAssertEqual(t.machines[0].projects[0].worktrees.map(\.name), ["main", "codex/x"])
    }
}
