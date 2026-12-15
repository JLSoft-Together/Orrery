import XCTest
import OrreryBridge
@testable import FeatureWorkspace

@MainActor
final class Round7WorkspaceTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "r7-\(UUID().uuidString)")! }

    func testStartLayoutFollowsRenameAndDelete() {
        let d = defaults()
        let store = LayoutStore(defaults: d)
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: "/p")
        store.save(l.snapshot(name: "Work"))
        store.setStart("Work")
        XCTAssertEqual(LayoutStore(defaults: d).startName, "Work")
        XCTAssertTrue(store.rename(from: "Work", to: "Deep"))
        XCTAssertEqual(store.startLayout?.name, "Deep")
        store.setStart("Missing")
        XCTAssertNil(store.startName)
        store.setStart("Deep")
        store.delete("Deep")
        XCTAssertNil(LayoutStore(defaults: d).startName)
    }

    func testForgetHidesUntilNewActivity() {
        let f = ProjectForget(defaults: defaults())
        let t0 = Date(timeIntervalSince1970: 1000)
        f.forget("m|p", now: t0)
        XCTAssertTrue(f.isHidden("m|p", lastActivity: t0.addingTimeInterval(-5)))
        XCTAssertTrue(f.isHidden("m|p", lastActivity: nil))
        XCTAssertFalse(f.isHidden("m|p", lastActivity: t0.addingTimeInterval(5)))
        f.heal("m|p", lastActivity: t0.addingTimeInterval(5))
        XCTAssertNil(f.stamps["m|p"])
        f.forget("x", now: t0)
        f.restore("x")
        XCTAssertFalse(f.isHidden("x", lastActivity: nil))
    }

    func testMruOrdersOpenProjects() {
        let e = [
            ProjectEntry(key: "a", name: "A", root: "/a", open: true),
            ProjectEntry(key: "b", name: "B", root: "/b", open: true),
            ProjectEntry(key: "c", name: "C", root: "/c", starred: true),
        ]
        XCTAssertEqual(ProjectSwitch.rank(e, mru: ["b", "a"], query: "").map(\.key), ["b", "a", "c"])
    }

    func testOverviewMovesLeftRight() {
        let items = (0..<4).map { OverviewItem(id: "\($0)", title: "t\($0)", icon: .terminal, subtitle: nil, status: nil, tail: [], description: nil, terminal: true) }
        var o = PaneOverview(items: items)
        o.move(dx: 1, dy: 0, columns: 2)
        XCTAssertEqual(o.selectedId, "1")
        o.move(dx: -1, dy: 0, columns: 2)
        o.move(dx: -1, dy: 0, columns: 2)
        XCTAssertEqual(o.selectedId, "3")
    }
}
