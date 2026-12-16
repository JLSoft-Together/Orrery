import AppKit
import FeatureWorkspace
import OrreryBridge
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class PaneCommandsTests: XCTestCase {
    private func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    private func decide(_ s: Shortcut, _ ctx: KeyContext = KeyContext()) -> KeyDecision {
        KeyRouter.decide(s, keyCode: 0, ctx: ctx, menuChords: [])
    }

    func testArrowChordsAreUniqueAndReachCommands() {
        let table: [(CommandId, String, Mods)] = [
            (.focusLeft, "←", [.command, .option]), (.focusRight, "→", [.command, .option]),
            (.focusUp, "↑", [.command, .option]), (.focusDown, "↓", [.command, .option]),
            (.swapLeft, "←", [.command, .option, .shift]), (.swapRight, "→", [.command, .option, .shift]),
            (.swapUp, "↑", [.command, .option, .shift]), (.swapDown, "↓", [.command, .option, .shift]),
            (.paneZoom, "↩", [.command, .shift]),
        ]
        for (cmd, key, mods) in table {
            let chord = Shortcut(key, mods)
            XCTAssertEqual(cmd.shortcut, chord)
            XCTAssertEqual(CommandId.allCases.filter { $0.shortcut == chord }, [cmd], cmd.rawValue)
            XCTAssertEqual(decide(chord), .command(cmd))
            XCTAssertEqual(decide(chord, KeyContext(terminalFocused: true)), .command(cmd), cmd.rawValue)
            XCTAssertEqual(decide(chord, KeyContext(modalOpen: true)), .pass)
        }
        XCTAssertNil(CommandId.dimInactive.shortcut)
    }

    func testTitlesInBothLanguages() {
        let ids: [CommandId] = [.paneZoom, .dimInactive, .focusLeft, .focusRight, .focusUp, .focusDown, .swapLeft, .swapRight, .swapUp, .swapDown]
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for c in ids { XCTAssertNotEqual(L.s(c.titleKey), c.titleKey, "\(c.rawValue) \(lang)") }
        }
        L.language = .system
    }

    func testPerformRoutesToWorkspaceModel() {
        let app = makeApp("pane.cmd.route")
        app.workspace.layout.openShell(title: "a", cwd: "/p")
        app.workspace.layout.splitRight(title: "b", cwd: "/p")
        app.workspace.layout.splitRight(title: "c", cwd: "/p")
        let ids = app.workspace.layout.groups.map(\.id)
        app.workspace.layout.focus(group: ids[1])
        app.perform(.focusRight)
        XCTAssertEqual(app.workspace.layout.focusedGroup?.id, ids[2])
        app.perform(.swapLeft)
        XCTAssertEqual(app.workspace.layout.tree?.leaves, [ids[0], ids[2], ids[1]])
        app.perform(.paneZoom)
        XCTAssertEqual(app.workspace.zoomActiveId, ids[2])
        app.perform(.paneZoom)
        XCTAssertNil(app.workspace.zoomActiveId)
        let dim = app.workspace.dimInactive
        app.perform(.dimInactive)
        XCTAssertEqual(app.workspace.dimInactive, !dim)
        app.workspace.dimInactive = dim
    }
}
