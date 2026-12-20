import AppKit
@testable import FeatureDisk
import FeatureTerminal
import FeatureWorkspace
import OrreryBridge
import OrreryUI
@testable import Router
import XCTest
@testable import AppShell

@MainActor
final class ParkedLazyTests: XCTestCase {
    func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testDeferredIdsAreInactiveTerminalTabsOnly() {
        let app = makeApp("parked.lazy.ids")
        for _ in 0..<3 { app.newShell() }
        let group = app.workspace.layout.groups[0]
        let ids = TerminalWiring.deferredTabIds(groups: app.workspace.layout.groups)
        XCTAssertEqual(ids, Set(group.tabs.map(\.id)).subtracting([group.active!.id]))
        XCTAssertEqual(ids.count, 2)
    }

    func testDeferredTabReportsParkedToCoreUntilMaterialized() {
        let app = makeApp("parked.lazy.facts")
        for _ in 0..<2 { app.newShell() }
        let layout = app.workspace.layout
        let hidden = layout.groups[0].tabs.first { $0.id != layout.groups[0].active!.id }!
        app.terminals.deferSpawn(TerminalWiring.deferredTabIds(groups: layout.groups))
        XCTAssertTrue(app.corePaneFacts.parked(hidden))
        XCTAssertFalse(app.corePaneFacts.parked(layout.groups[0].active!))
        let rail = CoreContexts.rail(layout, facts: app.corePaneFacts)
        XCTAssertEqual(rail.panes.first { $0.title == hidden.title && $0.state == "parked" }?.state, "parked")
        XCTAssertEqual(CoreContexts.savedWorkspace(rail).panes.filter { $0.parked == true }.count, 1)
        app.terminals.close(hidden.id)
        XCTAssertFalse(app.corePaneFacts.parked(hidden))
    }

    func testResumePlan() {
        let id = "12345678-1234-1234-1234-123456789abc"
        XCTAssertEqual(HistoryResumePlan.command(provider: .claude, sessionId: id), "claude --resume \(id)")
        XCTAssertEqual(HistoryResumePlan.command(provider: .codex, sessionId: id), "codex resume \(id)")
        XCTAssertTrue(AgentCommand.isSafe(HistoryResumePlan.command(provider: .claude, sessionId: id)))
        let ok = CoreResumeState.fixture(reason: nil)
        XCTAssertEqual(HistoryResumePlan.plan(provider: .claude, sessionId: id, cwd: "/w", state: ok), .open(command: "claude --resume \(id)", cwd: "/w"))
        XCTAssertEqual(HistoryResumePlan.plan(provider: .claude, sessionId: id, cwd: nil, state: ok), .blocked)
        XCTAssertEqual(HistoryResumePlan.plan(provider: .claude, sessionId: id, cwd: "/w", state: .fixture(reason: "running")), .blocked)
        XCTAssertEqual(HistoryResumePlan.plan(provider: .claude, sessionId: "x; rm", cwd: "/w", state: ok), .blocked)
    }

    func testResumeOpensShellPaneWithCommandAndReusesOpenOne() {
        let app = makeApp("parked.lazy.resume")
        let id = "12345678-1234-1234-1234-123456789abc"
        let row = HistoryRow(id: id, title: "T", project: "p", status: .idle, started: nil, minutes: nil, live: false, cwd: "/tmp", sessionId: id, model: "claude-opus-4")
        app.wireHistoryResume()
        app.history.resume(row)
        XCTAssertEqual(app.workspace.layout.allTabs.count, 1)
        XCTAssertEqual(app.workspace.layout.allTabs[0].command, "claude --resume \(id)")
        XCTAssertEqual(app.workspace.layout.allTabs[0].cwd, "/tmp")
        app.history.resume(row)
        XCTAssertEqual(app.workspace.layout.allTabs.count, 1)
        var noCwd = row
        noCwd.cwd = nil
        noCwd.id = "other"
        noCwd.sessionId = id.replacingOccurrences(of: "1", with: "2")
        app.history.resume(noCwd)
        XCTAssertEqual(app.workspace.layout.allTabs.count, 1)
    }
}

extension CoreResumeState {
    static func fixture(reason: String?) -> CoreResumeState {
        let json = reason.map { #"{"reason":"\#($0)"}"# } ?? "{}"
        return try! JSONDecoder().decode(CoreResumeState.self, from: Data(json.utf8))
    }
}
