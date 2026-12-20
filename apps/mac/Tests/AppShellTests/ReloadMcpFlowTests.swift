import XCTest
import OrreryBridge
import OrreryUI
import FeatureWorkspace
@testable import Router
@testable import AppShell

@MainActor
final class ReloadMcpFlowTests: XCTestCase {
    private func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testReloadOnPaneThisAppDidNotSpawnOnlyToastsAndNeverAsksOrKills() {
        let app = makeApp("reload.mcp.flow")
        app.newShell()
        let tab = app.workspace.layout.allTabs[0]
        app.reloadMcp(tab)
        XCTAssertEqual(app.toast?.title, L.s("ws.mcp.reload.help.attached"))
        XCTAssertNil(app.overlay)
    }

    func testGateOnlyAllowsQuietStatesOnOwnedPanes() {
        for status in [SessionStatus.idle, .done, .stale, .error] {
            XCTAssertEqual(McpReloadGate.gate(status: status, owned: true), .ready)
        }
        for status in [SessionStatus.working, .waiting, .unknown] {
            XCTAssertEqual(McpReloadGate.gate(status: status, owned: true), .busy)
        }
        XCTAssertEqual(McpReloadGate.gate(status: nil, owned: true), .busy)
        XCTAssertEqual(McpReloadGate.gate(status: .idle, owned: false), .notOwned)
        XCTAssertNotNil(McpReloadGate.busy.helpKey)
        XCTAssertNotNil(McpReloadGate.notOwned.helpKey)
        XCTAssertNil(McpReloadGate.ready.helpKey)
    }
}
