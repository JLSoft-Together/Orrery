import XCTest
import OrreryBridge
import OrreryUI
import FeatureLaunch
import FeatureWorkspace
@testable import Router
@testable import AppShell

@MainActor
final class P513bShellTests: XCTestCase {
    private func app(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testF2RenamesUnlessTypingOrModal() {
        func decide(_ ctx: KeyContext, mods: Mods = []) -> KeyDecision {
            KeyRouter.decide(Shortcut("F2", mods), keyCode: 120, ctx: ctx, menuChords: [])
        }
        XCTAssertEqual(decide(KeyContext()), .renameTab)
        XCTAssertEqual(decide(KeyContext(terminalFocused: true)), .renameTab)
        XCTAssertEqual(decide(KeyContext(textInputFocused: true)), .pass)
        XCTAssertEqual(decide(KeyContext(modalOpen: true)), .pass)
        XCTAssertEqual(decide(KeyContext(capturing: true)), .pass)
        XCTAssertEqual(decide(KeyContext(settingsOpen: true)), .pass)
        XCTAssertNotEqual(decide(KeyContext(), mods: .command), .renameTab)
    }

    func testRenameFocusedTabNeedsTabAndWorkspacePage() {
        let a = app("p513b.rename")
        a.workspace.layout = WorkspaceLayout()
        XCTAssertFalse(a.renameFocusedTab())
        let id = a.workspace.layout.openShell(title: "sh", cwd: nil)
        XCTAssertTrue(a.renameFocusedTab())
        XCTAssertEqual(a.workspace.renamingTabId, id)
        a.workspace.renamingTabId = nil
        a.page = .settings
        XCTAssertFalse(a.renameFocusedTab())
    }

    func testLaunchResumeReusesOpenPaneAndSkipsDefaults() {
        let a = app("p513b.resume")
        a.workspace.layout = WorkspaceLayout()
        let item = LaunchResumeItem(id: "s1", title: "Old", cwd: "/w/x", started: nil, command: "claude --resume s1")
        let r = LaunchRequest(machine: MachineInfo.localId, cwd: "/w/x", agent: .claude, project: "/w/x", resume: item)
        a.launch(r)
        XCTAssertEqual(a.workspace.layout.allTabs.count, 1)
        XCTAssertEqual(a.workspace.layout.allTabs.first?.command, "claude --resume s1")
        a.launch(r)
        XCTAssertEqual(a.workspace.layout.allTabs.count, 1)
        XCTAssertTrue(LaunchProjectDefaults.load(a.defaults).isEmpty)
        a.launch(LaunchRequest(machine: MachineInfo.localId, cwd: "/w/x", agent: .codex, project: "/w/x"))
        XCTAssertEqual(LaunchProjectDefaults.load(a.defaults).first?.agent, "codex")
    }

    func testQuickHomeOpensShellInHome() {
        let a = app("p513b.quick")
        a.workspace.layout = WorkspaceLayout()
        a.launchQuick(.home)
        XCTAssertEqual(a.workspace.layout.allTabs.first?.cwd, NSHomeDirectory())
        XCTAssertEqual(a.page, .workspace)
    }
}
