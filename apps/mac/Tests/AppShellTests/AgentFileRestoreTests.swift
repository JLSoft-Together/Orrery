import FeatureFiles
import FeatureWorkspace
import OrreryBridge
import OrreryUI
import XCTest
@testable import Router

@MainActor
final class AgentFileRestoreTests: XCTestCase {
    private func app(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    private func suite(_ name: String = #function) -> String {
        let suite = "ws.agentfiles." + name
        UserDefaults(suiteName: suite)!.removePersistentDomain(forName: suite)
        return suite
    }

    private func folder(_ names: [String]) throws -> String {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("ws-restore-\(UUID().uuidString.prefix(8))").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        for n in names { try "one\ntwo\n".write(to: dir.appendingPathComponent(n), atomically: true, encoding: .utf8) }
        addTeardownBlock { try? FileManager.default.removeItem(at: dir) }
        return dir.path
    }

    private func wait(_ check: () -> Bool) async {
        for _ in 0..<200 {
            if check() { return }
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTFail("timeout")
    }

    private func files(_ app: AppModel) -> [PaneTab] {
        app.workspace.layout.allTabs.filter { $0.source == .files }
    }

    private func shown(_ app: AppModel) -> [String?] {
        files(app).map { app.filesModel(tabId: $0.id)?.openPath.map { ($0 as NSString).lastPathComponent } }
    }

    private func relaunch(_ first: AppModel, _ suite: String) throws -> AppModel {
        first.restore.note(first.workspace.layout)
        first.restore.flush()
        let second = app(suite)
        second.openLayout(try XCTUnwrap(second.restore.previous))
        return second
    }

    func testAgentFilesComeBackAfterARelaunch() async throws {
        let suite = suite()
        let dir = try folder(["a", "b", "mine"])
        let first = app(suite)
        first.openTool(.files, cwd: dir)
        await first.filesModel(for: try XCTUnwrap(first.workspace.focusedTab)).open(dir + "/mine")
        _ = first.openAgentFile(key: "f1", root: dir, path: dir + "/a", line: nil, group: nil)
        _ = first.openAgentFile(key: "f2", root: dir, path: dir + "/b", line: nil, group: nil)
        await wait { self.shown(first) == ["mine", "a", "b"] }
        let second = try relaunch(first, suite)
        await wait { self.shown(second) == [nil, "a", "b"] }
        XCTAssertEqual(files(second).map(\.title), files(first).map(\.title))
        _ = second.openAgentFile(key: "f9", root: dir, path: dir + "/b", line: nil, group: nil)
        XCTAssertEqual(files(second).count, 3)
    }

    func testAMissingFileKeepsItsTabAndShowsTheError() async throws {
        let suite = suite()
        let dir = try folder(["a"])
        let first = app(suite)
        _ = first.openAgentFile(key: "f1", root: dir, path: dir + "/a", line: nil, group: nil)
        await wait { self.shown(first) == ["a"] }
        try FileManager.default.removeItem(atPath: dir + "/a")
        let second = try relaunch(first, suite)
        let tab = try XCTUnwrap(files(second).first)
        await wait { second.filesModel(tabId: tab.id)?.viewer == .failed(.notFound) }
        XCTAssertEqual(shown(second), ["a"])
        let third = try relaunch(second, suite)
        await wait { self.shown(third) == ["a"] }
        XCTAssertEqual(files(third).count, 1)
    }
}

@MainActor
final class AgentFileFollowTests: XCTestCase {
    func testOnlyAnAgentTabFollowsWhatIsBeingRead() throws {
        let name = "ws.agentfiles.follow"
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        let app = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
        app.openTool(.files, cwd: "/w")
        let mine = try XCTUnwrap(app.workspace.focusedTab).id
        app.followFile(mine, "/w/a")
        XCTAssertNil(app.workspace.layout.allTabs.first?.file)
        app.workspace.layout.setFile(mine, "/w/a")
        app.followFile(mine, "/w/b")
        XCTAssertEqual(app.workspace.layout.allTabs.first?.file, "/w/b")
        XCTAssertEqual(app.workspace.layout.snapshot(name: "x").groups.first?.tabs.first?.file, "/w/b")
    }

    func testALayoutSavedWithoutTheFieldStillLoads() throws {
        let json = #"{"name":"last","savedAt":"2026-12-01T00:00:00Z","groups":[{"weight":1,"activeIndex":0,"tabs":[{"kind":"files","title":"Files","cwd":"/w","mode":"terminal"}]}]}"#
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        let saved = try decoder.decode(SavedLayout.self, from: Data(json.utf8))
        XCTAssertNil(saved.groups[0].tabs[0].file)
        var layout = WorkspaceLayout()
        layout.restore(saved) { _ in true }
        XCTAssertEqual(layout.allTabs.map(\.source), [.files])
        XCTAssertNil(layout.allTabs[0].file)
    }
}
