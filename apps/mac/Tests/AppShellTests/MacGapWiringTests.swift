import XCTest
import FeatureWorkspace
@testable import FeatureFiles
@testable import FeatureGit
import FeatureNotify
@testable import FeatureRun
@testable import FeatureTerminal
@testable import OrreryBridge
import OrreryUI
@testable import Router

@MainActor
final class MacGapWiringTests: XCTestCase {
    private func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    private func logRemote(_ app: AppModel, cwd: String) throws -> (String, RemoteModel) {
        app.workspace.layout.openShell(title: "sh", cwd: cwd)
        app.perform(.gitLog)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .log })
        return (tab.id, try XCTUnwrap(app.logModel(for: tab).remote))
    }

    func testCiChipFollowsTheFocusedProjectAndOpensItsLog() throws {
        let app = makeApp("gap.wire.ci")
        let (id, remote) = try logRemote(app, cwd: "/work/proj")
        remote.setRepo(root: "/work/proj", branch: "feat/x")
        XCTAssertNil(app.ciLook)
        remote.ci = .ready(CiReport(state: .failure, runs: [], sha: "abcd"))
        XCTAssertEqual(app.ciLook, CiLook(tabId: id, state: .failure, branch: "feat/x"))
        app.page = .orbit
        app.openCi(try XCTUnwrap(app.ciLook))
        XCTAssertEqual(app.page, .workspace)
        XCTAssertEqual(app.workspace.focusedTab?.id, id)
        remote.ci = .ready(CiReport(state: .none, runs: [], sha: "abcd"))
        XCTAssertNil(app.ciLook)
        remote.ci = .ready(CiReport(state: .success, runs: [], sha: "abcd"))
        remote.setRepo(root: "/elsewhere", branch: "feat/x")
        remote.ci = .ready(CiReport(state: .success, runs: [], sha: "abcd"))
        XCTAssertNil(app.ciLook)
    }

    func testGitLogDiffsUseTheSecretMask() throws {
        let app = makeApp("gap.wire.mask")
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        app.perform(.gitLog)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .log })
        let secret = "password=hunter2secret"
        XCTAssertEqual(app.logModel(for: tab).mask(secret), NotificationText.mask(secret))
        XCTAssertNotEqual(app.logModel(for: tab).mask(secret), secret)
    }

    func testSetupTerminalOpensInTheWorktreeAndRunsTheScript() throws {
        let app = makeApp("gap.wire.setup")
        app.page = .orbit
        app.openSetupTerminal("/work/proj-wt/one", title: "setup one", script: "npm install")
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.cwd == "/work/proj-wt/one" })
        XCTAssertEqual(app.page, .workspace)
        XCTAssertEqual(tab.title, "setup one")
        XCTAssertEqual(app.terminals.pendingStartup(tab.id), "npm install")
    }

    func testFilesPaneProblemsOpenTheFileAtTheLine() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("gap-\(UUID().uuidString)").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try "a\nb\nc\nd\n".write(to: dir.appendingPathComponent("x.txt"), atomically: true, encoding: .utf8)
        let root = dir.path
        let app = makeApp("gap.wire.problem")
        app.run.handle(ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("session"), "session": .object(["id": .string("s"), "configId": .string("c"), "cwd": .string(root), "type": .string("flutter"), "state": .string("running"), "startedAt": .number(1)])])))
        app.run.handle(ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("error"), "sessionId": .string("s"), "error": .object(["file": .string("x.txt"), "line": .number(3), "col": .number(1), "message": .string("boom"), "severity": .string("error")])])))
        let item = try XCTUnwrap(app.run.problems.items(under: root).first)
        app.openProblem(item.file, line: item.line, root: root)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .files && $0.cwd == root })
        let files = app.filesModel(for: tab)
        for _ in 0..<2000 where files.focusLine != 2 { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertEqual(files.focusLine, 2)
        XCTAssertEqual(files.openPath.map { ($0 as NSString).lastPathComponent }, "x.txt")
        app.run.clearProblems(under: root)
        XCTAssertTrue(app.run.problems.items(under: root).isEmpty)
        app.openProblem("/etc/hosts", line: 1, root: root)
        XCTAssertEqual(files.openPath.map { ($0 as NSString).lastPathComponent }, "x.txt")
    }

    func testTurnReviewOpensAndClosesForALocalSession() {
        let d = UserDefaults(suiteName: "gap.wire.turn.\(UUID().uuidString)")!
        let app = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot(now: Date())), theme: ThemeStore(defaults: d), defaults: d)
        app.channels.channels = FakeChannels()
        app.openTurnReview(SessionRef(machine: "peer", id: "t1"))
        XCTAssertNil(app.overlay)
        app.openTurnReview(SessionRef(id: "t1"))
        guard case .turnReview(let model, _, _) = app.overlay else { return XCTFail("overlay") }
        XCTAssertEqual(model.prefer, "t1")
        app.closeTurnReview()
        XCTAssertNil(app.overlay)
    }
}
