import XCTest
import OrreryBridge
@testable import FeatureGit

final class CountingGit: GitSource, @unchecked Sendable {
    private let lock = NSLock()
    private var n = 0
    private let base = SampleGitSource()
    var statusCalls: Int { lock.withLock { n } }

    func status(repo: String) async throws -> [GitFileChange] {
        lock.withLock { n += 1 }
        return try await base.status(repo: repo)
    }

    func diff(repo: String, change: GitFileChange) async throws -> String { try await base.diff(repo: repo, change: change) }
    func worktrees(repo: String) async throws -> [GitWorktree] { try await base.worktrees(repo: repo) }
    func numstat(repo: String) async throws -> [String: GitNumstat] { [:] }
}

@MainActor
final class ChangesWatchTests: XCTestCase {
    func settle(_ ms: Int = 250) async { try? await Task.sleep(for: .milliseconds(ms)) }

    func testNotWatchingUntilVisible() async {
        let w = ManualRepoWatcher()
        let m = ChangesModel(repo: "/r", git: CountingGit(), watcher: w)
        XCTAssertEqual(w.active, 0)
        XCTAssertFalse(m.watching)
        m.setVisible(true)
        XCTAssertEqual(w.started, ["/r"])
        XCTAssertTrue(m.watching)
    }

    func testTickReloadsOnlyWhileVisible() async {
        let w = ManualRepoWatcher()
        let g = CountingGit()
        let m = ChangesModel(repo: "/r", git: g, watcher: w)
        await m.load()
        let base = g.statusCalls
        m.setVisible(true)
        await settle()
        let afterShow = g.statusCalls
        XCTAssertEqual(afterShow, base + 1)
        w.fire()
        await settle()
        XCTAssertEqual(g.statusCalls, afterShow + 1)
        m.setVisible(false)
        XCTAssertEqual(w.active, 0)
        w.fire()
        await settle()
        XCTAssertEqual(g.statusCalls, afterShow + 1)
    }

    func testEachShowLoadsExactlyOnce() async {
        let w = ManualRepoWatcher()
        let g = CountingGit()
        let m = ChangesModel(repo: "/r", git: g, watcher: w)
        m.setVisible(true)
        await settle()
        XCTAssertEqual(g.statusCalls, 1)
        m.setVisible(false)
        m.setVisible(true)
        await settle()
        XCTAssertEqual(g.statusCalls, 2)
    }

    func testHideCancelsPendingLoadTask() {
        let m = ChangesModel(repo: "/r", git: CountingGit(), watcher: ManualRepoWatcher())
        m.setVisible(true)
        XCTAssertNotNil(m.loadTask)
        m.setVisible(false)
        XCTAssertNil(m.loadTask)
    }

    func testDroppedModelReleasesWatcher() async {
        let w = ManualRepoWatcher()
        var m: ChangesModel? = ChangesModel(repo: "/r", git: CountingGit(), watcher: w)
        m?.setVisible(true)
        XCTAssertEqual(w.active, 1)
        m = nil
        await settle(50)
        XCTAssertEqual(w.active, 0)
    }

    func testHiddenCancelsNumstat() async {
        let g = GatedGit()
        g.numstatDelayMs = 300
        g.numstatValue = ["x": GitNumstat(added: 1, removed: 1)]
        let m = ChangesModel(repo: "/r", git: g, watcher: ManualRepoWatcher())
        m.setVisible(true)
        let t = Task { await m.load() }
        await settle(60)
        m.setVisible(false)
        await t.value
        await settle(450)
        XCTAssertTrue(m.stats.isEmpty)
    }

    func testEmptyRepoNeverWatches() {
        let w = ManualRepoWatcher()
        let m = ChangesModel(repo: "", git: CountingGit(), watcher: w)
        m.setVisible(true)
        XCTAssertEqual(w.active, 0)
    }
}

@MainActor
final class GitLogWatchTests: XCTestCase {
    func waitActive(_ w: ManualRepoWatcher, _ n: Int, seconds: Double = 8) async {
        let end = Date().addingTimeInterval(seconds)
        while w.active != n, Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
    }

    func testEngineWatchCmdStartsWatcherAndHiddenStopsIt() async throws {
        let repo = try LogRepo.make()
        defer { try? FileManager.default.removeItem(atPath: repo) }
        let w = ManualRepoWatcher()
        let m = GitLogModel(repo: repo, defaults: UserDefaults(suiteName: "logwatch.\(UUID().uuidString)")!, watcher: w)
        m.start()
        await waitActive(w, 1)
        XCTAssertEqual(w.active, 1)
        XCTAssertTrue(m.watching)
        m.setVisible(false)
        XCTAssertEqual(w.active, 0)
        XCTAssertFalse(m.watching)
        w.fire()
        m.setVisible(true)
        XCTAssertEqual(w.active, 1)
        m.stop()
        XCTAssertEqual(w.active, 0)
    }

    func testCmdParseKeepsRoot() {
        let cmds = GitLogCmd.parse("[{\"t\":\"watch\",\"root\":\"/r\"},{\"t\":\"unwatch\",\"root\":\"/r\"}]")
        XCTAssertEqual(cmds.map(\.kind), [.watch, .unwatch])
        XCTAssertEqual(cmds.map(\.root), ["/r", "/r"])
    }
}
