import XCTest
import SwiftUI
import AppKit
import SwiftTerm
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureWorkspace
@testable import FeatureTerminal
@testable import FeatureFiles
@testable import FeatureGit
@testable import FeatureRail

@MainActor
final class WorkspaceSceneTests: XCTestCase {
    static let now = Date(timeIntervalSince1970: 1_766_307_600)
    static let repo = "/Users/dev/work/orrery"

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private static let terminalText = [
        "\u{1b}[?25l",
        "\u{1b}[1;32mdev@mac\u{1b}[0m \u{1b}[1;34m~/work/orrery\u{1b}[0m \u{1b}[90m(main)\u{1b}[0m $ cargo test --locked -j 4\r\n",
        "   \u{1b}[1;32mCompiling\u{1b}[0m ui-base v0.1.0 (/Users/dev/work/orrery/apps/core/crates/ui-base)\r\n",
        "   \u{1b}[1;32mCompiling\u{1b}[0m core-vm v0.1.0 (/Users/dev/work/orrery/apps/core/crates/core-vm)\r\n",
        "\u{1b}[1;33mwarning\u{1b}[0m: unused variable: `rail`\r\n",
        "  \u{1b}[1;34m-->\u{1b}[0m src/rail/fold.rs:42:9\r\n",
        "\r\n",
        "    \u{1b}[1;32mFinished\u{1b}[0m `test` profile [unoptimized + debuginfo] target(s) in 18.42s\r\n",
        "     \u{1b}[1;32mRunning\u{1b}[0m unittests src/lib.rs\r\n",
        "\r\n",
        "running 4 tests\r\n",
        "test rail::fold::toggles ... \u{1b}[32mok\u{1b}[0m\r\n",
        "test rail::fold::persists ... \u{1b}[32mok\u{1b}[0m\r\n",
        "test rail::prefs::migrates ... \u{1b}[32mok\u{1b}[0m\r\n",
        "test rail::prefs::rejects_bad_key ... \u{1b}[31mFAILED\u{1b}[0m\r\n",
        "\r\n",
        "test result: \u{1b}[31mFAILED\u{1b}[0m. 3 passed; 1 failed; 0 ignored\r\n",
        "\u{1b}[1;32mdev@mac\u{1b}[0m \u{1b}[1;34m~/work/orrery\u{1b}[0m \u{1b}[90m(main)\u{1b}[0m $ ",
    ].joined()

    private func terminalRegistry(_ theme: ThemeId, tabs: [String]) -> TerminalRegistry {
        let reg = TerminalRegistry()
        for id in tabs {
            let term = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
            term.feed(byteArray: ArraySlice(Array(Self.terminalText.utf8)))
            reg.views[id] = term
        }
        return reg
    }

    private func terminalPane(_ reg: TerminalRegistry, _ theme: ThemeId, id: String) -> some View {
        TerminalPaneView(registry: reg, tabId: id, cwd: nil, palette: ThemeCatalog.palette(for: theme), focused: false)
            .background(ThemeCatalog.palette(for: theme).terminal.background.color)
    }

    func testTerminal() async {
        await SceneHarness.run(SceneSpec(id: "terminal", width: 1000, height: 560, settle: 0.6)) { _, theme in
            let reg = terminalRegistry(theme, tabs: ["t1"])
            return terminalPane(reg, theme, id: "t1")
        }
    }

    private func filesModel() async -> FilesModel {
        let m = FilesModel(root: Self.repo, source: SampleFileSource())
        await m.start()
        await m.toggle(Self.repo + "/src")
        await m.open(Self.repo + "/src/fold.rs")
        return m
    }

    func testFiles() async {
        await SceneHarness.run(SceneSpec(id: "files", width: 1100, height: 640)) { _, _ in
            FilesView(model: await filesModel())
        }
    }

    private func changesModel() async -> ChangesModel {
        let m = ChangesModel(repo: Self.repo, git: SampleGitSource(), defaults: SnapDefaults.make("scene-changes"))
        await m.load()
        return m
    }

    func testChanges() async {
        await SceneHarness.run(SceneSpec(id: "changes", width: 1100, height: 640)) { _, _ in
            ChangesView(model: await changesModel(), context: ChangesContext(review: nil))
        }
    }

    private func hooks(status: SessionStatus? = .working) -> WorkspaceHooks {
        WorkspaceHooks(
            header: { _ in PaneHeaderInfo(machine: "Local Mac", project: "orrery", branch: "main", status: status, changes: 4) },
            tabStatus: { _ in status }, newShell: {}, splitRight: {}, closeTab: { _ in }
        )
    }

    private func canvasModel() -> WorkspaceModel {
        let m = WorkspaceModel(defaults: SnapDefaults.make("scene-ws"))
        m.layout.openShell(title: "zsh", cwd: Self.repo)
        _ = m.layout.splitRight(title: "zsh", cwd: Self.repo)
        m.layout.openTool(.changes, title: "Changes", cwd: Self.repo)
        _ = m.layout.splitRight(title: "zsh", cwd: Self.repo, row: false)
        m.layout.openTool(.files, title: "Files", cwd: Self.repo)
        m.layout.focus(group: m.layout.groups[0].id)
        return m
    }

    private func canvas(_ theme: ThemeId) async -> some View {
        let model = canvasModel()
        let reg = terminalRegistry(theme, tabs: model.layout.allTabs.filter { $0.source == .shell }.map(\.id))
        let files = await filesModel()
        let changes = await changesModel()
        let hooks = hooks()
        return WorkspaceView(model: model, hooks: hooks) { tab, _ in
            switch tab.source {
            case .files: FilesView(model: files)
            case .changes: ChangesView(model: changes, context: ChangesContext(review: nil))
            default: self.terminalPane(reg, theme, id: tab.id)
            }
        }
    }

    func testWorkspaceCanvas() async {
        await SceneHarness.run(SceneSpec(id: "workspace-canvas", settle: 0.6)) { _, theme in await canvas(theme) }
    }

    func testWorkspaceCanvasNarrow() async {
        await SceneHarness.run(SceneSpec(id: "workspace-canvas", width: 375, height: 800, themes: [.orreryDark], settle: 0.6)) { _, theme in await canvas(theme) }
    }

    func testWorkspaceCanvasWide() async {
        await SceneHarness.run(SceneSpec(id: "workspace-canvas", width: 2560, height: 800, themes: [.orreryDark], settle: 0.6)) { _, theme in await canvas(theme) }
    }

    private func railModel() -> RailModel {
        let m = RailModel(defaults: SnapDefaults.make("scene-shell-rail"), gitFiles: nil)
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        m.update([RailMachineInput(info: local, state: MonitorState(snapshot: SampleData.snapshot(now: Self.now)))], noBranch: "-", now: Self.now)
        return m
    }

    private func shell<Main: View>(@ViewBuilder _ main: () -> Main) -> some View {
        let actions = RailActions(openSession: { _ in }, search: {}, inbox: {}, settings: {}, help: {})
        return HStack(spacing: 0) {
            AppRailView(selected: AppRailStops.workspace.id, waiting: 2) { _ in }
            RailView(model: railModel(), selectedSession: nil, inboxSelected: false, loading: false, actions: actions, showsPages: false)
            main()
                .padding(Space.md)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .shellCard(railShown: true, statusShown: false)
        }
        .environment(AgeClock(now: Self.now))
    }

    func testShellEmpty() async {
        await SceneHarness.run(SceneSpec(id: "shell-empty")) { _, _ in
            let hooks = self.hooks()
            return shell {
                WorkspaceView(model: WorkspaceModel(defaults: SnapDefaults.make("scene-shell-empty")), hooks: hooks) { _, _ in EmptyView() }
            }
        }
    }

}
