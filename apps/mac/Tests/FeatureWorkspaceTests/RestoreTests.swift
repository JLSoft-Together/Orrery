import XCTest
import OrreryBridge
@testable import FeatureWorkspace

@MainActor
final class RestoreTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "restore-\(UUID().uuidString)")! }

    func tab(_ kind: SavedKind, _ cwd: String?, sid: String? = nil) -> SavedTab {
        SavedTab(kind: kind, sessionId: sid, title: "t", cwd: cwd, mode: .terminal)
    }

    func layout() -> SavedLayout {
        SavedLayout(name: "last", savedAt: Date(), groups: [
            SavedGroup(weight: 0.5, activeIndex: 1, tabs: [tab(.shell, "/a"), tab(.shell, "/b"), tab(.changes, "/b")]),
            SavedGroup(weight: 0.5, activeIndex: 0, tabs: [tab(.shell, "/b")]),
        ])
    }

    func testModeParseDefaultsToAsk() {
        XCTAssertEqual(RestoreMode.read(nil), .ask)
        XCTAssertEqual(RestoreMode.read("auto"), .auto)
        XCTAssertEqual(RestoreMode.read("off"), .off)
        XCTAssertEqual(RestoreMode.read("true"), .ask)
    }

    func testDecide() {
        let run = RestoreRun(first: true, unclean: true)
        XCTAssertEqual(RestoreDecision.decide(run: run, mode: .ask, hasLast: true, noPanes: true), .picker(unclean: true))
        XCTAssertEqual(RestoreDecision.decide(run: run, mode: .auto, hasLast: true, noPanes: true), .auto)
        XCTAssertEqual(RestoreDecision.decide(run: run, mode: .off, hasLast: true, noPanes: true), .nothing)
        XCTAssertEqual(RestoreDecision.decide(run: run, mode: .auto, hasLast: true, noPanes: false), .nothing)
        XCTAssertEqual(RestoreDecision.decide(run: run, mode: .ask, hasLast: false, noPanes: true), .nothing)
        XCTAssertEqual(RestoreDecision.decide(run: RestoreRun(first: false, unclean: false), mode: .ask, hasLast: true, noPanes: true), .nothing)
    }

    func testProjectsCountOnlyRunnableTabs() {
        let p = layout().restoreProjects
        XCTAssertEqual(p.map(\.key), ["/a", "/b"])
        XCTAssertEqual(p.map(\.tabs), [1, 2])
        XCTAssertEqual(p[1].name, "b")
    }

    func testFilterKeepsChosenProjectsAndRemapsActive() {
        let l = layout().filtered(.run(["/b"]))
        XCTAssertEqual(l.groups[0].tabs.map(\.cwd), ["/b", "/b"])
        XCTAssertEqual(l.groups[0].activeIndex, 0)
        XCTAssertEqual(l.groups.count, 2)
    }

    func testLayoutOnlyDropsShellsButKeepsTools() {
        let l = layout().filtered(.layoutOnly)
        XCTAssertEqual(l.groups[0].tabs.map(\.kind), [.changes])
        XCTAssertTrue(l.groups[1].tabs.isEmpty)
    }

    func testGoneShellsDropped() {
        let l = layout().filtered(.run(["/a", "/b"]), gone: ["/a"])
        XCTAssertEqual(l.groups[0].tabs.count, 2)
    }

    func testPickerDefaultsAllLiveAndToggles() {
        var p = RestorePicker(projects: layout().restoreProjects, gone: ["/a"])
        XCTAssertEqual(p.choice, .run(["/b"]))
        XCTAssertEqual(p.runCount, 2)
        p.toggle("/a")
        XCTAssertFalse(p.isPicked("/a"))
        p.toggleAll()
        XCTAssertEqual(p.choice, .layoutOnly)
        p.toggleAll()
        XCTAssertEqual(p.choice, .run(["/b"]))
    }

    func testRestoredLayoutRebuildsShellsWithoutSessions() {
        var w = WorkspaceLayout()
        w.restore(layout().filtered(.run(["/b"]))) { _ in false }
        XCTAssertEqual(w.allTabs.map(\.cwd), ["/b", "/b", "/b"])
    }

    func testStoreUncleanUntilFinish() {
        let d = defaults()
        var w = WorkspaceLayout()
        w.openShell(title: "z", cwd: "/p")
        let first = RestoreStore(defaults: d)
        XCTAssertNil(first.previous)
        XCTAssertFalse(first.unclean)
        first.note(w)
        first.flush()
        let crashed = RestoreStore(defaults: d)
        XCTAssertEqual(crashed.previous?.paneCount, 1)
        XCTAssertTrue(crashed.unclean)
        crashed.finish(w)
        let clean = RestoreStore(defaults: d)
        XCTAssertFalse(clean.unclean)
        XCTAssertNotNil(clean.previous)
    }

    func testEmptyLayoutNeverOverwritesLastWhileRunning() {
        let d = defaults()
        var w = WorkspaceLayout()
        w.openShell(title: "z", cwd: "/p")
        let s = RestoreStore(defaults: d)
        s.note(w)
        s.flush()
        s.note(WorkspaceLayout())
        s.flush()
        XCTAssertEqual(RestoreStore(defaults: d).previous?.paneCount, 1)
    }

    func testQuitWithoutEverOpeningPanesKeepsTheOldSnapshot() {
        let d = defaults()
        var w = WorkspaceLayout()
        w.openShell(title: "z", cwd: "/p")
        let first = RestoreStore(defaults: d)
        first.note(w)
        first.finish(w)
        let second = RestoreStore(defaults: d)
        XCTAssertEqual(second.previous?.paneCount, 1)
        second.finish(WorkspaceLayout())
        XCTAssertEqual(RestoreStore(defaults: d).previous?.paneCount, 1)
    }

    func testClosingEveryPaneThenQuittingClearsTheSnapshot() {
        let d = defaults()
        var w = WorkspaceLayout()
        w.openShell(title: "z", cwd: "/p")
        let s = RestoreStore(defaults: d)
        s.note(w)
        s.flush()
        XCTAssertNotNil(RestoreStore(defaults: d).previous)
        s.finish(WorkspaceLayout())
        let next = RestoreStore(defaults: d)
        XCTAssertNil(next.previous)
        XCTAssertFalse(next.unclean)
    }

    func testWritesAreDebouncedAndFinishWritesTheLatest() async {
        let d = defaults()
        var w = WorkspaceLayout()
        w.openShell(title: "a", cwd: "/p")
        let s = RestoreStore(defaults: d, delay: .milliseconds(80))
        s.note(w)
        XCTAssertNil(d.data(forKey: RestoreStore.lastKey))
        w.openShell(title: "b", cwd: "/p")
        s.note(w)
        XCTAssertNil(d.data(forKey: RestoreStore.lastKey))
        try? await Task.sleep(for: .milliseconds(250))
        XCTAssertEqual(RestoreStore(defaults: d).previous?.paneCount, 2)
        w.openShell(title: "c", cwd: "/p")
        s.note(w)
        XCTAssertEqual(RestoreStore(defaults: d).previous?.paneCount, 2)
        s.finish(w)
        XCTAssertEqual(RestoreStore(defaults: d).previous?.paneCount, 3)
    }

    func testPickerButtonCountMatchesTheRunnableTabsTheRestoreKeeps() {
        let saved = layout()
        let gone: Set<String> = ["/a"]
        let picker = RestorePicker(projects: saved.restoreProjects, gone: gone)
        let kept = saved.filtered(picker.choice, gone: gone).groups.flatMap(\.tabs).filter { $0.kind == .shell || $0.kind == .session }
        XCTAssertEqual(picker.runCount, kept.count)
    }
}
