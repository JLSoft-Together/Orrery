import FeatureTerminal
import FeatureWorkspace
import OrreryBridge
import OrreryUI
import Synchronization
import XCTest
@testable import Router

private final class QuietPane: HubPane {
    let killed = Mutex(0)
    let typed = Mutex(0)
    func input(_ bytes: [UInt8]) -> Bool {
        typed.withLock { $0 += 1 }
        return true
    }
    func resize(cols: Int, rows: Int) {}
    func detach() {}
    func kill() { killed.withLock { $0 += 1 } }
    func bookmarks() -> [HubBookmark] { [] }
    func toggleBookmark(line: Int) -> HubBookmarkToggle? { nil }
}

private final class RequestHub: TerminalHub {
    let pane = QuietPane()
    let opens = Mutex<[HubOpen]>([])
    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        let n = opens.withLock {
            $0.append(what)
            return $0.count
        }
        let (events, cont) = AsyncStream<HubEvent>.makeStream()
        cont.yield(.ready(id: "pty-\(n)", pid: 100 + n, cwd: "/private/tmp", replay: false))
        return HubSession(pane: pane, events: events)
    }
    func ownerOf(_ pid: Int) async -> String? { nil }
    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool { true }
    func menuChoices(owner: String) async -> HubMenu? { nil }
    func answerMenu(owner: String, item: Int) async -> Bool { true }
}

@MainActor
final class WorkspaceRequestsTests: XCTestCase {
    private var seq: UInt64 = 0

    private func make(_ name: String = #function) -> (AppModel, RequestHub) {
        let suite = "ws.requests." + name
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let app = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
        let hub = RequestHub()
        app.terminals.hub = hub
        return (app, hub)
    }

    private func send(_ app: AppModel, _ items: PaneRequest...) {
        seq += UInt64(items.count)
        var batch: PaneRequestBatch? = PaneRequestBatch(seq: seq, items: items)
        app.paneRequests.take = {
            defer { batch = PaneRequestBatch(seq: batch?.seq ?? 0, items: []) }
            return batch
        }
        app.drainPaneRequests()
    }

    private func wait(_ ok: () -> Bool) async {
        for _ in 0..<400 where !ok() { try? await Task.sleep(nanoseconds: 5_000_000) }
        XCTAssertTrue(ok())
    }

    func testAnAgentOpenSpawnsInTheBackgroundWithItsTicketAndKeepsFocus() async {
        let (app, hub) = make()
        app.newShell()
        let mine = app.workspace.layout.focusedTab!.id
        app.page = .usage
        send(app, .open(PaneOpenRequest(key: "p1", preset: "claude", cwd: "/private/tmp", ticket: "tk", group: app.workspace.layout.groups[0].id)))
        XCTAssertEqual(app.workspace.layout.allTabs.count, 2)
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine)
        XCTAssertEqual(app.page, .usage)
        let tab = app.tab(core: "p1")!
        XCTAssertEqual([tab.command, tab.cwd], ["claude", "/private/tmp"])
        XCTAssertEqual(app.corePaneFacts.paneKey(tab), "p1")
        await wait { app.terminals.paneId(tab.id) != nil }
        XCTAssertEqual(hub.opens.withLock { $0 }, [.ticket(preset: "claude", cwd: "/private/tmp", resume: nil, ticket: "tk")])
        XCTAssertEqual(app.tab(core: "pty-1")?.id, tab.id)
        XCTAssertEqual(app.tab(core: "p1")?.id, tab.id)
        XCTAssertEqual(hub.pane.typed.withLock { $0 }, 0)
        app.drainPaneRequests()
        XCTAssertEqual(app.workspace.layout.allTabs.count, 2)
        app.terminals.closeAll()
    }

    func testTheMirrorCarriesSequenceOriginSessionAndAgentPreset() async {
        let (app, _) = make()
        send(app, .open(PaneOpenRequest(key: "p1", preset: "codex", cwd: "/private/tmp")))
        let tab = app.tab(core: "p1")!
        func saved() -> CoreSavedWorkspace { app.savedWorkspace(CoreContexts.rail(app.workspace.layout, facts: app.corePaneFacts)) }
        XCTAssertEqual(saved().panes, [CoreSavedPane(key: "p1", preset: "codex", kind: "term", cwd: "/private/tmp")])
        XCTAssertEqual(saved().seq, seq)
        await wait { app.terminals.paneId(tab.id) != nil }
        XCTAssertEqual(saved().panes, [CoreSavedPane(key: "pty-1", preset: "codex", kind: "term", cwd: "/private/tmp", sessionId: "pty-1", origin: "p1")])
        send(app, .rename(key: "p1", name: "Build"))
        XCTAssertEqual(app.workspace.layout.allTabs[0].title, "Build")
        XCTAssertEqual(saved().tabs[0].name, "Build")
        app.terminals.closeAll()
    }

    func testRevealAndShowBringThePaneForward() {
        let (app, _) = make()
        app.newShell()
        let mine = app.workspace.layout.focusedTab!.id
        app.page = .usage
        send(app, .open(PaneOpenRequest(key: "p1", cwd: "/private/tmp", reveal: true)))
        XCTAssertEqual(app.page, .workspace)
        XCTAssertEqual(app.workspace.layout.focusedTab?.coreKey, "p1")
        send(app, .show(key: mine, path: nil, line: nil, focus: true))
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine)
        app.revealCorePane("p1")
        XCTAssertEqual(app.workspace.layout.focusedTab?.coreKey, "p1")
        app.terminals.closeAll()
    }

    func testCloseRemovesThePaneAndConfirmAsksEveryTime() async {
        let (app, hub) = make()
        send(app, .open(PaneOpenRequest(key: "p1", cwd: "/private/tmp")), .open(PaneOpenRequest(key: "p2", cwd: "/private/tmp")), .open(PaneOpenRequest(key: "p3", cwd: "/private/tmp")))
        await wait { app.workspace.layout.allTabs.allSatisfy { app.terminals.paneId($0.id) != nil } }
        send(app, .close(key: "p1", confirm: false))
        XCTAssertNil(app.tab(core: "p1"))
        XCTAssertNil(app.overlay)
        XCTAssertEqual(hub.pane.killed.withLock { $0 }, 1)
        send(app, .close(key: "p2", confirm: true), .close(key: "p3", confirm: true))
        XCTAssertNotNil(app.tab(core: "p2"))
        guard case .confirm(let first) = app.overlay else { return XCTFail("no confirm") }
        first.run()
        XCTAssertNil(app.tab(core: "p2"))
        XCTAssertNotNil(app.tab(core: "p3"))
        await wait { app.overlay != nil }
        guard case .confirm = app.overlay else { return XCTFail("no second confirm") }
        app.overlay = nil
        try? await Task.sleep(nanoseconds: 30_000_000)
        XCTAssertNotNil(app.tab(core: "p3"))
        XCTAssertNil(app.overlay)
        app.terminals.closeAll()
    }

    func testAParkedTabWakesInPlaceWithoutFocus() async {
        let (app, hub) = make()
        for _ in 0..<2 { app.newShell() }
        let front = app.workspace.layout.focusedTab!.id
        let asleep = app.workspace.layout.allTabs.first { $0.id != front }!
        app.terminals.deferSpawn([asleep.id])
        XCTAssertTrue(app.terminals.isParked(asleep.id))
        send(app, .wake(key: asleep.id))
        await wait { app.terminals.paneId(asleep.id) != nil }
        XCTAssertFalse(app.terminals.isParked(asleep.id))
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, front)
        XCTAssertEqual(hub.opens.withLock { $0.count }, 1)
        app.terminals.closeAll()
    }

    func testResumingAParkedSessionReusesItsTab() async {
        let (app, hub) = make()
        let id = "12345678-1234-1234-1234-123456789abc"
        let old = app.workspace.layout.openShell(title: "T", cwd: "/private/tmp", command: "claude --resume \(id)")
        app.terminals.deferSpawn([old])
        send(app, .open(PaneOpenRequest(key: "p1", preset: "claude", cwd: "/private/tmp", resume: id)))
        XCTAssertEqual(app.workspace.layout.allTabs.map(\.id), [old])
        XCTAssertEqual(app.tab(core: "p1")?.id, old)
        await wait { app.terminals.paneId(old) != nil }
        XCTAssertEqual(hub.opens.withLock { $0 }, [.agentResume(preset: "claude", cwd: "/private/tmp", model: nil, resume: id)])
        app.terminals.closeAll()
    }

    func testAShownFileOpensItsToolTabBehindTheCurrentOne() async throws {
        let (app, _) = make()
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("ws-req-\(UUID().uuidString.prefix(8))").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("a.txt").path
        try "one\ntwo\nthree\n".write(toFile: file, atomically: true, encoding: .utf8)
        app.newShell()
        let mine = app.workspace.layout.focusedTab!.id
        send(app, .open(PaneOpenRequest(key: "f1", kind: .file, cwd: dir.path, path: file, line: 2)))
        let tab = app.tab(core: "f1")!
        XCTAssertEqual(tab.source, .files)
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine)
        await wait { app.filesModel(tabId: tab.id)?.openPath == file }
        app.terminals.closeAll()
    }

    func testAnOpenWithoutAGroupJoinsTheFocusedOneAndANamedGroupWins() {
        let (app, _) = make()
        app.newShell()
        app.workspace.layout.splitRight(title: "r", cwd: nil)
        let groups = app.workspace.layout.groups.map(\.id)
        XCTAssertEqual(app.workspace.layout.focusedGroupId, groups[1])
        send(app, .open(PaneOpenRequest(key: "p1", cwd: "/private/tmp", reveal: true)), .open(PaneOpenRequest(key: "p2", cwd: "/private/tmp", group: groups[0])))
        XCTAssertEqual(app.workspace.layout.groups[1].tabs.last?.coreKey, "p1")
        XCTAssertEqual(app.workspace.layout.groups[0].tabs.last?.coreKey, "p2")
        app.terminals.closeAll()
    }

    private func folder(_ names: [String]) throws -> String {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("ws-files-\(UUID().uuidString.prefix(8))").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        for n in names { try "one\ntwo\n".write(to: dir.appendingPathComponent(n), atomically: true, encoding: .utf8) }
        addTeardownBlock { try? FileManager.default.removeItem(at: dir) }
        return dir.path
    }

    private func shown(_ app: AppModel) -> [String?] {
        app.workspace.layout.allTabs.filter { $0.source == .files }.map { app.filesModel(tabId: $0.id)?.openPath.map { ($0 as NSString).lastPathComponent } }
    }

    func testEachAgentFileGetsItsOwnTabAndTheOneBeingReadStays() async throws {
        let (app, _) = make()
        let dir = try folder(["a", "b", "c", "mine"])
        app.openTool(.files, cwd: dir)
        let mine = app.workspace.layout.focusedTab!
        await app.filesModel(for: mine).open(dir + "/mine")
        send(app, .open(PaneOpenRequest(key: "f1", kind: .file, cwd: dir, path: dir + "/a")), .show(key: "f1", path: dir + "/b", line: nil, focus: false), .open(PaneOpenRequest(key: "f2", kind: .file, cwd: dir, path: dir + "/c")))
        await wait { self.shown(app) == ["mine", "a", "b", "c"] }
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine.id)
        XCTAssertEqual(app.workspace.layout.allTabs.map(\.coreKey), [nil, nil, "f1", "f2"])
        send(app, .show(key: "f1", path: dir + "/a", line: 2, focus: true))
        await wait { app.filesModel(tabId: app.workspace.layout.allTabs[1].id)?.focusLine == 1 }
        XCTAssertEqual(shown(app), ["mine", "a", "b", "c"])
        XCTAssertEqual(app.workspace.layout.focusedTab?.coreKey, "f1")
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, app.workspace.layout.allTabs[1].id)
        app.terminals.closeAll()
    }

    func testAgentFilesReuseTheOldestUnseenTabAfterTheMax() async throws {
        let (app, _) = make()
        let names = (0..<10).map { "f\($0)" }
        let dir = try folder(names)
        app.newShell()
        for n in names {
            send(app, .open(PaneOpenRequest(key: "k-" + n, kind: .file, cwd: dir, path: dir + "/" + n)))
            await wait { self.shown(app).contains(n) && app.paneRequests.files.aimed.isEmpty }
        }
        XCTAssertEqual(shown(app), ["f8", "f9"] + (2..<8).map { "f\($0)" })
        app.terminals.closeAll()
    }

    func testMoveKeepsFocusAndDropsAnEmptyGroup() {
        var l = WorkspaceLayout()
        let a = l.openShell(title: "a", cwd: nil)
        let b = l.splitRight(title: "b", cwd: nil)!
        l.activate(a)
        let to = l.groups[0].id
        XCTAssertTrue(l.moveBackground(b, to: to))
        XCTAssertEqual(l.groups.count, 1)
        XCTAssertEqual(l.focusedTab?.id, a)
        XCTAssertEqual(l.allTabs.map(\.id), [a, b])
        XCTAssertTrue(l.closed.isEmpty)
        XCTAssertFalse(l.moveBackground(b, to: "nope"))
    }

    func testResumeCommandsKeepTheirSession() {
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: false, cwd: "/w", command: "claude --resume s1"), .agentResume(preset: "claude", cwd: "/w", model: nil, resume: "s1"))
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: false, cwd: "/w", command: "codex resume s1"), .agentResume(preset: "codex", cwd: "/w", model: nil, resume: "s1"))
    }

    func testMirrorWritesNeverOverlap() async {
        let w = WorkspaceMirrorWriter(delayMs: 5)
        var running = 0
        var most = 0
        var written: [String] = []
        w.write = { json in
            running += 1
            most = max(most, running)
            try? await Task.sleep(nanoseconds: 60_000_000)
            running -= 1
            written.append(json)
            return true
        }
        w.submit("a")
        try? await Task.sleep(nanoseconds: 30_000_000)
        w.submit("b")
        try? await Task.sleep(nanoseconds: 30_000_000)
        w.submit("c")
        await wait { written.last == "c" }
        XCTAssertEqual(most, 1)
        XCTAssertEqual(written.first, "a")
    }
}
