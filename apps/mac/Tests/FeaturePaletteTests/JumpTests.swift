import XCTest
import OrreryUI
import OrreryBridge
@testable import FeaturePalette

@MainActor
final class JumpTests: XCTestCase {
    func machines() -> [JumpMachine] {
        [
            JumpMachine(id: "local", name: "Mac", projects: [
                JumpProject(id: "p1", name: "orrery", worktrees: [
                    JumpWorktree(id: "w1", branch: "main", sessions: [
                        JumpSession(id: "a", title: "Alpha", status: .idle, since: "2026-12-17T10:00:00Z"),
                        JumpSession(id: "b", title: "Beta", status: .waiting, since: "2026-12-17T08:00:00Z", agents: ["reviewer", "builder"]),
                        JumpSession(id: "c", title: "Gamma", status: .working, since: "2026-12-17T09:00:00Z"),
                    ]),
                    JumpWorktree(id: "w2", branch: "feat-jump", sessions: [JumpSession(id: "d", title: "Delta", status: .working, since: "2026-12-17T11:00:00Z")]),
                ]),
            ]),
        ]
    }

    func build(_ ms: [JumpMachine], opened: @escaping (String, String) -> Void = { _, _ in }) -> [PaletteItem] {
        JumpBuilder.items(ms, open: opened)
    }

    func testNeedsFirstThenRunningByRecencyThenWorktreesAndProjects() {
        let items = build(machines())
        let ids = items.map(\.id)
        XCTAssertEqual(Array(ids.prefix(4)), ["s.local.b", "s.local.d", "s.local.c", "s.local.a"])
        XCTAssertEqual(Array(ids.dropFirst(4)), ["w.local.w1", "w.local.w2", "p.local.p1"])
        XCTAssertTrue(items.allSatisfy { $0.scope == "sessions" })
    }

    func testSingleMachineHasNoMachineRowAndSubtitleHasBranchAndAgents() {
        let items = build(machines())
        XCTAssertFalse(items.contains { $0.id.hasPrefix("m.") })
        let beta = items.first { $0.id == "s.local.b" }
        XCTAssertEqual(beta?.subtitle, "orrery / main, reviewer, builder")
    }

    func testMultipleMachinesAddMachineRows() {
        var ms = machines()
        ms.append(JumpMachine(id: "m2", name: "Studio", projects: [JumpProject(id: "p9", name: "web", worktrees: [JumpWorktree(id: "w9", branch: "dev", sessions: [JumpSession(id: "z", title: "Zed", status: .idle)])])]))
        let items = build(ms)
        XCTAssertTrue(items.contains { $0.id == "m.local" })
        XCTAssertTrue(items.contains { $0.id == "m.m2" })
        XCTAssertEqual(items.first { $0.id == "s.m2.z" }?.subtitle, "Studio / web / dev")
    }

    func testFuzzyByProjectBranchAndAgentAndEnterOpens() {
        var opened: [String] = []
        let model = PaletteModel.jump(items: build(machines()) { opened.append("\($0):\($1)") })
        var closed = 0
        model.dismiss = { closed += 1 }
        model.query = "feat-jump"
        XCTAssertEqual(model.rows.first?.item?.id, "s.local.d")
        model.query = "reviewer"
        XCTAssertEqual(model.rows.compactMap(\.item?.id), ["s.local.b"])
        model.handle(.submit)
        XCTAssertEqual(opened, ["local:b"])
        XCTAssertEqual(closed, 1)
    }

    func testLockIgnoresPrefixAndTab() {
        let model = PaletteModel.jump(items: build(machines()))
        XCTAssertEqual(model.scope, .sessions)
        model.query = ">alpha"
        XCTAssertEqual(model.scope, .sessions)
        XCTAssertEqual(model.parsed.text, ">alpha")
        model.query = ""
        model.handle(.tab)
        XCTAssertEqual(model.scope, .sessions)
        XCTAssertEqual(model.kitName, "jump")
        XCTAssertEqual(model.rows.count, 7)
    }

    func testWorktreeAndProjectRowsOpenLatestSession() {
        var opened: [String] = []
        let items = build(machines()) { opened.append($1) }
        items.first { $0.id == "w.local.w1" }?.run()
        items.first { $0.id == "p.local.p1" }?.run()
        XCTAssertEqual(opened, ["a", "d"])
    }
}
