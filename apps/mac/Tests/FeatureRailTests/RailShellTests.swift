import XCTest
import OrreryBridge
@testable import FeatureRail

private func ref(_ id: String) -> SessionRef { SessionRef(machine: "local", id: id) }

private func session(_ id: String, _ title: String) -> RailSessionNode {
    RailSessionNode(id: id, title: title, status: .idle, provider: .claude, model: nil, since: nil, agents: [])
}

private func tree() -> RailTree {
    let wt1 = RailWorktreeNode(id: "a#main", name: "main", path: "/a", linked: false, sessions: [session("s1", "Sửa lỗi đăng nhập"), session("s2", "Refactor rail")])
    let wt2 = RailWorktreeNode(id: "a#feat", name: "feat/tiếng-việt", path: "/a2", linked: true, sessions: [session("s3", "Docs")])
    let wt3 = RailWorktreeNode(id: "b#main", name: "main", path: "/b", linked: false, sessions: [session("s4", "Deploy")])
    let a = RailProjectNode(id: "a", name: "Orrery", worktrees: [wt1, wt2])
    let b = RailProjectNode(id: "b", name: "Landing", worktrees: [wt3])
    let m = RailMachineNode(id: MachineInfo.localId, name: "Local", reach: .online, role: nil, projects: [a, b])
    return RailTree(machines: [m], waitingCount: 0, taskCount: 0)
}

final class RailFilterTests: XCTestCase {
    func testFoldRemovesDiacriticsAndCase() {
        XCTAssertEqual(RailFilter.fold("Đăng Nhập"), "dang nhap")
        XCTAssertEqual(RailFilter.fold("Sửa lỗi"), "sua loi")
    }

    func testTokensAllMustMatch() {
        XCTAssertTrue(RailFilter.matches(RailFilter.tokens("sua dang"), ["Sửa lỗi đăng nhập"]))
        XCTAssertFalse(RailFilter.matches(RailFilter.tokens("sua xyz"), ["Sửa lỗi đăng nhập"]))
        XCTAssertTrue(RailFilter.matches([], ["anything"]))
    }

    func testEmptyQueryKeepsTree() {
        XCTAssertEqual(RailFilter.apply(tree(), query: "  "), tree())
    }

    func testMatchesTitleKeepsAncestors() {
        let out = RailFilter.apply(tree(), query: "dang nhap")
        XCTAssertEqual(out.machines[0].projects.map(\.name), ["Orrery"])
        XCTAssertEqual(out.machines[0].projects[0].worktrees.map(\.name), ["main"])
        XCTAssertEqual(out.machines[0].projects[0].worktrees[0].sessions.map(\.id), ["s1"])
    }

    func testProjectNameKeepsWholeProject() {
        let out = RailFilter.apply(tree(), query: "orrery")
        XCTAssertEqual(RailFilter.sessionCount(out), 3)
        XCTAssertEqual(out.machines[0].projects.map(\.name), ["Orrery"])
    }

    func testBranchMatchKeepsWorktreeSessions() {
        let out = RailFilter.apply(tree(), query: "tieng viet")
        XCTAssertEqual(out.machines[0].projects[0].worktrees.map(\.name), ["feat/tiếng-việt"])
        XCTAssertEqual(RailFilter.sessionCount(out), 1)
    }

    func testNoMatchDropsMachine() {
        XCTAssertTrue(RailFilter.apply(tree(), query: "zzz").machines.isEmpty)
    }
}

final class RailSelectMoveTests: XCTestCase {
    let order = ["a", "b", "c", "d", "e"].map(ref)

    func testPlainMoveSelectsSingle() {
        var s = RailSelect()
        s.move(.by(1), extend: false, in: order, from: ref("b"))
        XCTAssertEqual(s.refs, [ref("c")])
        s.move(.by(1), extend: false, in: order, from: nil)
        XCTAssertEqual(s.refs, [ref("d")])
        XCTAssertEqual(s.cursor, ref("d"))
    }

    func testMoveClampsAtEnds() {
        var s = RailSelect()
        s.move(.last, extend: false, in: order, from: nil)
        s.move(.by(1), extend: false, in: order, from: nil)
        XCTAssertEqual(s.refs, [ref("e")])
        s.move(.first, extend: false, in: order, from: nil)
        s.move(.by(-1), extend: false, in: order, from: nil)
        XCTAssertEqual(s.refs, [ref("a")])
    }

    func testShiftExtendsFromAnchor() {
        var s = RailSelect()
        s.move(.by(1), extend: false, in: order, from: ref("b"))
        s.move(.by(1), extend: true, in: order, from: nil)
        s.move(.by(1), extend: true, in: order, from: nil)
        XCTAssertEqual(s.ordered(in: order), [ref("c"), ref("d"), ref("e")])
        s.move(.by(-1), extend: true, in: order, from: nil)
        XCTAssertEqual(s.ordered(in: order), [ref("c"), ref("d")])
    }

    func testShiftFromFallbackAnchorsThere() {
        var s = RailSelect()
        s.move(.by(1), extend: true, in: order, from: ref("a"))
        XCTAssertEqual(s.ordered(in: order), [ref("a"), ref("b")])
    }

    func testHomeEndExtend() {
        var s = RailSelect()
        s.move(.by(1), extend: false, in: order, from: ref("b"))
        s.move(.last, extend: true, in: order, from: nil)
        XCTAssertEqual(s.ordered(in: order), [ref("c"), ref("d"), ref("e")])
    }
}

final class RailProjectOrderTests: XCTestCase {
    func ids(_ t: RailTree) -> [String] { t.machines[0].projects.map(\.name) }

    func testApplyOrdersKnownFirstThenRest() {
        XCTAssertEqual(ids(RailProjectOrder.apply(tree(), order: ["p:b"])), ["Landing", "Orrery"])
        XCTAssertEqual(ids(RailProjectOrder.apply(tree(), order: [])), ["Orrery", "Landing"])
    }

    func testMovedDownAndUp() {
        let v = ["p:a", "p:b", "p:c"]
        XCTAssertEqual(RailProjectOrder.moved([], visible: v, source: "p:a", target: "p:c"), ["p:b", "p:c", "p:a"])
        XCTAssertEqual(RailProjectOrder.moved([], visible: v, source: "p:c", target: "p:a"), ["p:c", "p:a", "p:b"])
        XCTAssertNil(RailProjectOrder.moved([], visible: v, source: "p:a", target: "p:a"))
        XCTAssertNil(RailProjectOrder.moved([], visible: v, source: "p:a", target: "p:zzz"))
    }

    func testMovedKeepsHiddenKeys() {
        let out = RailProjectOrder.moved(["p:x", "p:a"], visible: ["p:a", "p:b"], source: "p:a", target: "p:b")
        XCTAssertEqual(out, ["p:b", "p:a", "p:x"])
    }

    func testMovedCapsAtLimit() {
        let many = (0..<300).map { "p:\($0)" }
        XCTAssertEqual(RailProjectOrder.moved(many, visible: ["p:0", "p:1"], source: "p:0", target: "p:1")?.count, RailProjectOrder.limit)
    }

    func testShifted() {
        XCTAssertEqual(RailProjectOrder.shifted(visible: ["a", "b", "c"], id: "b", by: -1), ["b", "a", "c"])
        XCTAssertNil(RailProjectOrder.shifted(visible: ["a", "b"], id: "a", by: -1))
    }
}

@MainActor
final class RailModelShellTests: XCTestCase {
    func model() -> RailModel {
        let d = UserDefaults(suiteName: "rail-shell-\(UUID().uuidString)")!
        return RailModel(defaults: d, gitFiles: nil)
    }

    func inputs() -> [RailMachineInput] {
        [RailMachineInput(info: RailTreeTests.local, state: MonitorState(snapshot: SampleData.snapshot()))]
    }

    func testFilterNarrowsRowsAndExpandsFolds() {
        let m = model()
        m.update(inputs(), noBranch: "-")
        let all = m.rows.count
        m.toggle("p:orrery")
        m.setFilterDraft("zzzzzz")
        m.commitFilter()
        XCTAssertTrue(m.rows.isEmpty)
        XCTAssertTrue(m.filtering)
        m.clearFilter()
        XCTAssertFalse(m.filtering)
        m.toggle("p:orrery")
        XCTAssertEqual(m.rows.count, all)
    }

    func testFoldProjectsClosesAndOpensEveryProjectOfTheMachine() {
        let m = model()
        m.update(inputs(), noBranch: "-")
        let all = m.rows.count
        m.foldProjects(machine: RailTreeTests.local.id, true)
        XCTAssertTrue(m.rows.allSatisfy { !$0.isSession })
        m.foldProjects(machine: "other", false)
        XCTAssertLessThan(m.rows.count, all)
        m.foldProjects(machine: RailTreeTests.local.id, false)
        XCTAssertEqual(m.rows.count, all)
    }

    func testFilterDebouncedThenApplied() async throws {
        let m = model()
        m.update(inputs(), noBranch: "-")
        m.setFilterDraft("zzzzzz")
        XCTAssertEqual(m.filter, "")
        try await Task.sleep(for: .milliseconds(250))
        XCTAssertEqual(m.filter, "zzzzzz")
        XCTAssertTrue(m.rows.isEmpty)
    }

    func testToggleRailCollapsesAndRestoresWidth() {
        let m = model()
        m.resize(by: -30)
        let before = m.width
        XCTAssertFalse(m.railHidden)
        m.toggleRail()
        XCTAssertTrue(m.railHidden)
        XCTAssertEqual(m.width, RailWidth.minimum)
        m.toggleRail()
        XCTAssertEqual(m.width, before)
    }

    func testToggleRailFromFreshUsesStandard() {
        let m = model()
        m.setWidth(RailWidth.minimum)
        XCTAssertTrue(m.railHidden)
        m.toggleRail()
        XCTAssertEqual(m.width, RailWidth.standard)
    }

    func testProjectOrderPersists() {
        let d = UserDefaults(suiteName: "rail-order-\(UUID().uuidString)")!
        let a = RailModel(defaults: d, gitFiles: nil)
        a.setProjectOrder(["p:x"])
        XCTAssertEqual(RailModel(defaults: d, gitFiles: nil).projectOrder, ["p:x"])
    }

    func testMoveSelectionUsesRowOrder() {
        let m = model()
        m.update(inputs(), noBranch: "-")
        m.moveSelection(.first, extend: false, fallback: nil)
        XCTAssertEqual(m.selection.count, 1)
        m.moveSelection(.last, extend: true, fallback: nil)
        XCTAssertEqual(m.selection.count, m.sessionOrder.count)
    }
}

final class RailSessionDragTests: XCTestCase {
    func testPayloadRoundTripAndLegacyKey() {
        let ref = SessionRef(machine: "m", id: "s")
        XCTAssertEqual(RailPinDrop.parse(RailPinDrop.payload(ref)), ref)
        XCTAssertEqual(RailPinDrop.parse("m|s"), ref)
        XCTAssertNil(RailPinDrop.parse("ws.session:nobar"))
        XCTAssertEqual(RailPinDrop.payload(ref), "ws.session:m|s")
    }
}
