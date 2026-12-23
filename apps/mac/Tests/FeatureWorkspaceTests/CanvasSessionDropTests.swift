import XCTest
import OrreryBridge
@testable import FeatureWorkspace

@MainActor
final class CanvasSessionDropTests: XCTestCase {
    private func model() -> WorkspaceModel {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.sdrop.\(UUID().uuidString)")!)
        m.layout.openShell(title: "a", cwd: "/p")
        return m
    }

    func testParseRoundTrip() {
        let ref = SessionRef(machine: "m1", id: "s9")
        XCTAssertEqual(CanvasDropPayload.parse(CanvasDropPayload.sessionPayload(ref)), .session(ref))
        XCTAssertNil(CanvasDropPayload.parse("ws.session:nobar"))
        XCTAssertNil(CanvasDropPayload.parse("ws.session:|x"))
    }

    func testDropNewSessionUsesMetaAndSplits() {
        let m = model()
        let ref = SessionRef(machine: "local", id: "s1")
        m.sessionMeta = { _ in (title: "Build", cwd: "/p") }
        let g = m.layout.groups[0].id
        XCTAssertTrue(m.dropExternal(.session(ref), onto: g, zone: "right"))
        let tab = m.layout.focusedTab!
        XCTAssertEqual(tab.session, ref)
        XCTAssertEqual(tab.title, "Build")
        XCTAssertEqual(tab.cwd, "/p")
        XCTAssertEqual(m.layout.groups.count, 2)
    }

    func testDropOpenSessionMovesItIntoCenter() {
        let m = model()
        let ref = SessionRef(machine: "local", id: "s1")
        m.layout.openSession(ref, title: "S", cwd: "/p")
        let first = m.layout.groups[0].id
        m.layout.openShell(title: "b", cwd: "/p")
        XCTAssertTrue(m.dropExternal(.session(ref), onto: first, zone: "right"))
        XCTAssertEqual(m.layout.allTabs.filter { $0.session == ref }.count, 1)
    }

    func testDropWithoutMetaFallsBackToId() {
        let m = model()
        let ref = SessionRef(machine: "local", id: "s2")
        XCTAssertTrue(m.dropExternal(.session(ref), onto: m.layout.groups[0].id, zone: "center"))
        XCTAssertEqual(m.layout.focusedTab?.title, "s2")
        XCTAssertFalse(m.dropExternal(.session(ref), onto: "missing", zone: "center"))
    }
}

@MainActor
final class CanvasSessionPlaceTests: XCTestCase {
    func testPlaceSessionOnMissingGroupReturnsNilAndKeepsSourceTab() {
        var layout = WorkspaceLayout()
        let ref = SessionRef(machine: "local", id: "s1")
        layout.openSession(ref, title: "S", cwd: "/p")
        layout.openShell(title: "b", cwd: "/p")
        let before = layout.allTabs.map(\.id)
        XCTAssertNil(layout.placeSession(ref, title: "S", cwd: "/p", onto: "missing", zone: "right"))
        XCTAssertEqual(layout.allTabs.map(\.id), before)
    }

    func testPlaceSessionInFullLayoutKeepsTab() {
        var layout = WorkspaceLayout()
        let ref = SessionRef(machine: "local", id: "s1")
        layout.openSession(ref, title: "S", cwd: "/p")
        for _ in 0..<WorkspaceLayout.defaultMax { _ = layout.splitRight(title: "x", cwd: "/p") }
        let count = layout.allTabs.count
        let target = layout.groups[layout.groups.count - 1].id
        let placed = layout.placeSession(ref, title: "S", cwd: "/p", onto: target, zone: "right")
        XCTAssertNotNil(placed)
        XCTAssertEqual(layout.allTabs.count, count)
        XCTAssertEqual(layout.allTabs.filter { $0.session == ref }.count, 1)
    }

    func testRejectedDropRaisesCallback() {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.sdrop.\(UUID().uuidString)")!)
        m.layout.openShell(title: "a", cwd: "/p")
        var raised = 0
        m.onDropRejected = { raised += 1 }
        XCTAssertFalse(m.dropExternal(.session(SessionRef(machine: "local", id: "s")), onto: "missing", zone: "center"))
        XCTAssertEqual(raised, 1)
        XCTAssertTrue(m.dropExternal(.session(SessionRef(machine: "local", id: "s")), onto: m.layout.groups[0].id, zone: "center"))
        XCTAssertEqual(raised, 1)
    }
}
