import XCTest
import OrreryBridge
import OrreryUI
import FeatureWorkspace
@testable import Router
@testable import AppShell

private final class SentFeed: @unchecked Sendable {
    private let lock = NSLock()
    private var all: [String] = []

    var sent: [String] {
        lock.lock()
        defer { lock.unlock() }
        return all
    }

    func add(_ text: String) {
        lock.lock()
        all.append(text)
        lock.unlock()
    }
}

private struct SentSource: SessionSource {
    let label = "sent"
    let feed: SentFeed
    var derived: (any DerivedFeed)? { nil }
    func updates() -> AsyncStream<SourceUpdate> {
        AsyncStream { c in
            c.yield(.state(.live))
            c.finish()
        }
    }
    func send(_ text: String) async { feed.add(text) }
}

@MainActor
final class N4ShellTests: XCTestCase {
    private func app(_ suite: String, source: any SessionSource = FixtureSource()) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: source), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testNotifySettingsAreSentWhenLiveAndOnChange() async {
        let feed = SentFeed()
        let a = app("n4.notify", source: SentSource(feed: feed))
        a.settings.prefs.setFlag("quiet", true)
        a.syncNotifyPrefs()
        XCTAssertTrue(feed.sent.isEmpty)
        a.monitor.start()
        for _ in 0..<200 where a.monitor.isStale { await Task.yield() }
        a.syncNotifyPrefs()
        a.settings.prefs.setFlag("toast", false)
        for _ in 0..<2000 where feed.sent.filter({ $0.contains("notify.update") }).count < 2 { await Task.yield() }
        let updates = feed.sent.filter { $0.contains("notify.update") }
        XCTAssertEqual(updates.count, 2)
        XCTAssertTrue(updates.contains { $0.contains("\"toast\":false") })
    }

    func testDropWithoutTerminalExplainsAndTypesNothing() {
        let a = app("n4.drop")
        a.page = .inbox
        XCTAssertFalse(a.pasteDroppedFiles("/a"))
        XCTAssertEqual(a.toast?.title, L.s("agentChoice.none"))
        XCTAssertFalse(a.pasteDroppedFiles(""))
    }

    func testDropPathsSkipControlCharacters() {
        let urls = [URL(fileURLWithPath: "/a\nb"), URL(fileURLWithPath: "/ok")]
        XCTAssertEqual(DropPaths.extract(urls), ["/ok"])
    }

    func testSessionMenuOffersBesideAndReveal() {
        let a = app("n4.menu")
        a.monitor.start()
        let ref = SessionRef(machine: MachineInfo.localId, id: SampleData.snapshot().terminals[0].id)
        let fixture = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot()), theme: ThemeStore(defaults: a.defaults), defaults: a.defaults)
        let ids = fixture.sessionMenu(ref).map(\.id)
        XCTAssertTrue(ids.contains("beside"))
        XCTAssertTrue(ids.contains("reveal"))
    }

    func testOpenBesideMovesTheSessionIntoItsOwnGroup() {
        let a = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot()), theme: ThemeStore(defaults: UserDefaults(suiteName: "n4.beside")!), defaults: UserDefaults(suiteName: "n4.beside.d")!)
        a.workspace.layout = WorkspaceLayout()
        let terminals = SampleData.snapshot().terminals
        a.openSession(SessionRef(machine: MachineInfo.localId, id: terminals[0].id))
        a.openBeside(SessionRef(machine: MachineInfo.localId, id: terminals[1].id))
        XCTAssertEqual(a.workspace.layout.groups.count, 2)
    }
}
