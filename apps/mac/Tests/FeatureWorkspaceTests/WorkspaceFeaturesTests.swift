import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class ReopenTests: XCTestCase {
    func testReopenRestoresAnchorWithNewIdAndNoCommand() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        let b = l.openShell(title: "b", cwd: "/x", command: "claude")
        l.openShell(title: "c", cwd: nil)
        l.close(b)
        XCTAssertTrue(l.canReopen)
        let back = l.reopenClosed()
        XCTAssertEqual(back?.title, "b")
        XCTAssertNotEqual(back?.id, b)
        XCTAssertNil(back?.command)
        XCTAssertEqual(l.groups[0].tabs.map(\.title), ["a", "b", "c"])
        XCTAssertEqual(l.focusedTab?.id, back?.id)
        XCTAssertFalse(l.canReopen)
        XCTAssertNil(l.reopenClosed())
    }

    func testReopenRecreatesGroupAtIndex() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: nil)
        let right = l.splitRight(title: "b", cwd: nil)!
        l.close(right)
        XCTAssertEqual(l.groups.count, 1)
        l.reopenClosed()
        XCTAssertEqual(l.groups.count, 2)
        XCTAssertEqual(l.groups[1].tabs.map(\.title), ["b"])
        XCTAssertEqual(l.groups.map(\.weight).reduce(0, +), 1, accuracy: 0.0001)
    }

    func testReopenSessionAlreadyOpenActivatesExisting() {
        var l = WorkspaceLayout()
        let s = l.openSession("s1", title: "S", cwd: nil)
        l.close(s)
        let again = l.openSession("s1", title: "S", cwd: nil)
        l.openShell(title: "z", cwd: nil)
        let r = l.reopenClosed()
        XCTAssertEqual(r?.id, again)
        XCTAssertEqual(l.allTabs.count, 2)
        XCTAssertEqual(l.focusedTab?.id, again)
    }

    func testStackMax10() {
        var l = WorkspaceLayout()
        for i in 0..<14 { l.close(l.openShell(title: "\(i)", cwd: nil)) }
        XCTAssertEqual(l.closed.count, 10)
        XCTAssertEqual(l.reopenClosed()?.title, "13")
    }
}

final class SavedLayoutTests: XCTestCase {
    func testRoundTripAndMissingSessions() {
        var l = WorkspaceLayout()
        l.openSession(SessionRef(machine: "m", id: "s1"), title: "S1", cwd: "/p")
        l.openShell(title: "sh", cwd: "/p", command: "claude")
        l.openTool(.changes, title: "Ch", cwd: "/p")
        l.splitRight(title: "r", cwd: nil)
        l.openSession(SessionRef(id: "gone"), title: "G", cwd: nil)
        let snap = l.snapshot(name: "n", now: Date(timeIntervalSince1970: 100))
        XCTAssertEqual(snap.paneCount, 5)
        let data = try! JSONEncoder().encode(snap)
        let decoded = try! JSONDecoder().decode(SavedLayout.self, from: data)
        XCTAssertEqual(decoded, snap)

        var other = WorkspaceLayout()
        let old = other.openShell(title: "old", cwd: nil)
        let removed = other.restore(decoded) { $0.id != "gone" }
        XCTAssertEqual(removed, [old])
        XCTAssertEqual(other.allTabs.count, 4)
        XCTAssertNil(other.allTabs.first { $0.title == "G" })
        XCTAssertNil(other.allTabs.first { $0.title == "sh" }?.command)
        XCTAssertEqual(other.groups.map(\.weight).reduce(0, +), 1, accuracy: 0.0001)
        XCTAssertFalse(other.allTabs.contains { $0.id == old })
        XCTAssertEqual(other.allTabs.first { $0.title == "S1" }?.session, SessionRef(machine: "m", id: "s1"))
    }

    func testEmptyGroupDropped() {
        var l = WorkspaceLayout()
        l.openSession("gone", title: "G", cwd: nil)
        l.splitRight(title: "r", cwd: nil)
        let snap = l.snapshot(name: "n")
        var o = WorkspaceLayout()
        o.restore(snap) { _ in false }
        XCTAssertEqual(o.groups.count, 1)
        XCTAssertEqual(o.groups[0].weight, 1, accuracy: 0.0001)
    }
}

@MainActor
final class LayoutStoreTests: XCTestCase {
    private func defaults() -> UserDefaults {
        let d = UserDefaults(suiteName: "layouts-\(UUID().uuidString)")!
        return d
    }

    private func layout(_ name: String, _ t: Double) -> SavedLayout {
        SavedLayout(name: name, savedAt: Date(timeIntervalSince1970: t), groups: [])
    }

    func testOverwriteCapRenamePersist() {
        let d = defaults()
        let s = LayoutStore(defaults: d)
        for i in 0..<25 { s.save(layout("n\(i)", Double(i))) }
        XCTAssertEqual(s.layouts.count, 20)
        XCTAssertEqual(s.layouts.first?.name, "n24")
        s.save(layout("n24", 500))
        XCTAssertEqual(s.layouts.count, 20)
        XCTAssertEqual(s.layouts.first?.savedAt, Date(timeIntervalSince1970: 500))
        XCTAssertFalse(s.rename(from: "n24", to: "n23"))
        XCTAssertTrue(s.rename(from: "n24", to: "fresh"))
        s.delete("n23")
        let again = LayoutStore(defaults: d)
        XCTAssertEqual(again.layouts.count, 19)
        XCTAssertEqual(again.layouts.first?.name, "fresh")
    }
}

@MainActor
final class WorkspaceModelTests: XCTestCase {
    func testMruAndPrune() {
        let m = WorkspaceModel()
        let a = m.layout.openShell(title: "a", cwd: nil)
        let b = m.layout.openShell(title: "b", cwd: nil)
        XCTAssertEqual(m.mru, [b, a])
        m.activate(a)
        XCTAssertEqual(m.mru, [a, b])
        m.layout.close(a)
        XCTAssertEqual(m.mru, [b])
    }

    func testFocusMode() {
        let m = WorkspaceModel()
        let a = m.layout.openShell(title: "a", cwd: nil)
        let b = m.layout.openShell(title: "b", cwd: nil)
        XCTAssertFalse(m.isFocusMode)
        m.toggleFocus()
        XCTAssertTrue(m.isFocusMode)
        m.activate(a)
        XCTAssertFalse(m.isFocusMode)
        m.activate(b)
        XCTAssertTrue(m.isFocusMode)
        m.layout.close(b)
        XCTAssertTrue(m.focusTabs.isEmpty)
        XCTAssertFalse(m.isFocusMode)
    }
}

final class PaneOverviewTests: XCTestCase {
    private func items() -> [OverviewItem] {
        let tabs = [
            PaneTab(id: "1", source: .shell, title: "Alpha", cwd: "/x"),
            PaneTab(id: "2", source: .shell, title: "Đường", cwd: nil),
            PaneTab(id: "3", source: .changes, title: "Ch", cwd: "/y"),
        ]
        return PaneOverview.items(tabs: tabs, mru: ["2", "3", "1"], source: OverviewSource(tail: { _ in (0..<9).map { "l\($0)" } }))
    }

    func testOrderTailAndDescription() {
        let it = items()
        XCTAssertEqual(it.map(\.id), ["2", "3", "1"])
        XCTAssertEqual(it[0].tail.count, 6)
        XCTAssertEqual(it[0].tail.last, "l8")
        XCTAssertTrue(it[1].tail.isEmpty)
        XCTAssertNotNil(it[1].description)
    }

    func testStartAtAndWrap() {
        var o = PaneOverview(items: items(), startAt: 1)
        XCTAssertEqual(o.selectedId, "3")
        o.next()
        o.next()
        XCTAssertEqual(o.selectedId, "2")
        o.previous()
        XCTAssertEqual(o.selectedId, "1")
        XCTAssertEqual(PaneOverview(items: items(), startAt: 9).selectedId, "1")
    }

    func testFilterAndMove() {
        var o = PaneOverview(items: items())
        o.setQuery("duong")
        XCTAssertEqual(o.visible.map(\.id), ["2"])
        o.setQuery("")
        o.move(dx: 0, dy: 1, columns: 2)
        XCTAssertEqual(o.selectedId, "1")
        o.move(dx: 0, dy: -1, columns: 5)
        XCTAssertEqual(o.selectedId, "2")
        o.move(dx: -1, dy: 0, columns: 2)
        XCTAssertEqual(o.selectedId, "1")
    }

    func testEmpty() {
        var o = PaneOverview(items: [])
        o.next()
        XCTAssertNil(o.selectedId)
    }
}

@MainActor
final class ProjectSwitchTests: XCTestCase {
    func testRank() {
        let e = [
            ProjectEntry(key: "a", name: "Zeta", root: "/z", open: true),
            ProjectEntry(key: "b", name: "Beta", root: "/b", starred: true),
            ProjectEntry(key: "c", name: "Alpha", root: "/a"),
            ProjectEntry(key: "d", name: "Open2", root: "/o", open: true),
        ]
        XCTAssertEqual(ProjectSwitch.rank(e, mru: ["d", "a"], query: "").map(\.key), ["d", "a", "b", "c"])
        XCTAssertEqual(ProjectSwitch.rank(e, mru: [], query: "").map(\.key), ["d", "a", "b", "c"])
    }

    func testQueryFoldsDiacritics() {
        let e = [ProjectEntry(key: "a", name: "Đường Hầm", root: "/p", branch: "Fix-Lỗi")]
        XCTAssertEqual(ProjectSwitch.rank(e, mru: [], query: "duong ham").count, 1)
        XCTAssertEqual(ProjectSwitch.rank(e, mru: [], query: "loi").count, 1)
        XCTAssertEqual(ProjectSwitch.rank(e, mru: [], query: "nope").count, 0)
    }

    func testMruStore() {
        let d = UserDefaults(suiteName: "mru-\(UUID().uuidString)")!
        let m = ProjectMRU(defaults: d)
        for i in 0..<70 { m.touch("k\(i)") }
        m.touch("k30")
        XCTAssertEqual(m.keys.count, 60)
        XCTAssertEqual(m.keys.first, "k30")
        XCTAssertEqual(ProjectMRU(defaults: d).keys.first, "k30")
    }
}
