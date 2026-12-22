import XCTest
import FeatureWorkspace
@testable import FeatureGit
import FeatureNotify
@testable import OrreryBridge
import OrreryUI
@testable import Router

@MainActor
final class StatusFeedTests: XCTestCase {
    private func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testShareNamesShellPanesAsShell() {
        XCTAssertEqual(AppModel.shareAgent("claude --resume x"), "claude")
        XCTAssertEqual(AppModel.shareAgent("codex"), "codex")
        XCTAssertEqual(AppModel.shareAgent(nil), "shell")
        XCTAssertEqual(AppModel.shareAgent("npm run dev"), "shell")
        XCTAssertEqual(AppModel.shareAgent(AgentCommand.codexReview), "shell")
    }

    func testCiChipShowsWithoutAnOpenGitLog() async {
        let app = makeApp("n2.ci")
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        app.toolModels.ci.resolve = { _ in ("/work/proj", "feat/x") }
        await app.followCi()
        let remote = app.toolModels.ci.remote
        XCTAssertEqual(remote?.branch, "feat/x")
        XCTAssertNil(app.ciLook)
        try? await Task.sleep(for: .milliseconds(50))
        remote?.ci = .ready(CiReport(state: .failure, runs: [], sha: "abcd"))
        XCTAssertEqual(app.ciLook, CiLook(tabId: "", state: .failure, branch: "feat/x", root: "/work/proj"))
        app.openCi(app.ciLook!)
        XCTAssertEqual(app.workspace.focusedTab?.source, .log)
    }

    func testBranchIsReadFromHead() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("n2-\(UUID().uuidString)").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let git = Process()
        git.executableURL = URL(fileURLWithPath: "/usr/bin/git")
        git.arguments = ["init", "-q", "-b", "feat/y", dir.path]
        try git.run()
        git.waitUntilExit()
        XCTAssertEqual(CiFeed.head(dir.path)?.branch, "feat/y")
        try "0123456789012345678901234567890123456789\n".write(to: dir.appendingPathComponent(".git/HEAD"), atomically: true, encoding: .utf8)
        XCTAssertNil(CiFeed.head(dir.path)?.branch)
    }

    func testShellTabHeaderCarriesTheLimitReset() throws {
        let app = makeApp("n2.limit")
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        let tab = try XCTUnwrap(app.workspace.focusedTab)
        XCTAssertNil(app.header(for: tab).limitResetsAt)
        app.toolModels.limits.byTab[tab.id] = "2030-01-01T00:00:00Z"
        XCTAssertEqual(app.header(for: tab).limitResetsAt, "2030-01-01T00:00:00Z")
    }
}
