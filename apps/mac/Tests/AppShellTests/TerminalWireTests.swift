import AppKit
import FeatureSettings
import FeatureWorkspace
import OrreryBridge
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class TerminalWireTests: XCTestCase {
    func decide(_ s: Shortcut, _ ctx: KeyContext = KeyContext(), matched: CommandId? = nil) -> KeyDecision {
        KeyRouter.decide(s, keyCode: 0, ctx: ctx, menuChords: [], matched: matched)
    }

    func testTerminalKeepsFindAndLineJumpChords() {
        let term = KeyContext(terminalFocused: true)
        for s in [Shortcut("f", .command), Shortcut("↑", .command), Shortcut("↓", .command)] {
            XCTAssertEqual(decide(s, term, matched: .palette), .pass, s.display)
            XCTAssertEqual(decide(s, term), .pass, s.display)
        }
        XCTAssertEqual(decide(Shortcut("f", .command), KeyContext(), matched: .palette), .command(.palette))
        XCTAssertEqual(decide(Shortcut("k", .command), term), .command(.palette))
        XCTAssertEqual(decide(Shortcut("f", [.command, .shift]), term, matched: .palette), .command(.palette))
    }

    func testAnswerNextChordIsUniqueAndTerminalKeepsIt() {
        let chord = Shortcut("q", [.control, .option])
        XCTAssertEqual(CommandId.answerNext.shortcut, chord)
        XCTAssertEqual(CommandId.allCases.filter { $0.shortcut == chord }, [.answerNext])
        XCTAssertEqual(decide(chord), .command(.answerNext))
        XCTAssertEqual(decide(chord, KeyContext(terminalFocused: true)), .pass)
        XCTAssertEqual(decide(chord, KeyContext(capturing: true)), .pass)
        XCTAssertEqual(decide(chord, KeyContext(modalOpen: true)), .pass)
    }

    func testAnswerNextHasTitleInBothLanguages() {
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            XCTAssertNotEqual(L.s(CommandId.answerNext.titleKey), CommandId.answerNext.titleKey)
        }
        L.language = .system
    }

    func testFileRoute() {
        XCTAssertEqual(TerminalWiring.fileRoute(path: "/p/a.swift", root: "/p", exists: true), .files(root: "/p"))
        XCTAssertEqual(TerminalWiring.fileRoute(path: "/p/a.swift", root: "/p/", exists: true), .files(root: "/p/"))
        XCTAssertEqual(TerminalWiring.fileRoute(path: "/pp/a.swift", root: "/p", exists: true), .reveal)
        XCTAssertEqual(TerminalWiring.fileRoute(path: "/x/a.swift", root: nil, exists: true), .reveal)
        XCTAssertEqual(TerminalWiring.fileRoute(path: "/p/a.swift", root: "/p", exists: false), .none)
    }

    func testParkedTabIds() {
        func row(_ pane: String?, _ state: String, row: Bool = true) -> CoreRailItem {
            CoreRailItem(key: "k\(pane ?? "-")", kind: "pane", paneKey: pane, tabKey: nil, agent: nil, task: nil, state: state, count: 0, focused: false, isRow: row)
        }
        let tabs = [
            PaneTab(id: "t1", source: .shell, title: "a", cwd: nil),
            PaneTab(id: "t2", source: .shell, title: "b", cwd: nil),
            PaneTab(id: "t3", source: .shell, title: "c", cwd: nil),
        ]
        let key: (PaneTab) -> String = { "p-" + $0.id }
        let ids = TerminalWiring.parkedTabIds(rows: [row("p-t1", "parked"), row("p-t2", "working"), row("p-t3", "parked", row: false)], tabs: tabs, paneKey: key)
        XCTAssertEqual(ids, ["t1"])
        XCTAssertEqual(TerminalWiring.parkedTabIds(rows: [], tabs: tabs, paneKey: key), [])
    }

    func testTipRouting() {
        XCTAssertEqual(TipRouting.action(for: .newShell), "newTab")
        XCTAssertEqual(TipRouting.action(for: .splitRight), "split")
        XCTAssertEqual(TipRouting.action(for: .closeTab), "closePane")
        XCTAssertEqual(TipRouting.action(for: .needsYou), "attention")
        XCTAssertNil(TipRouting.action(for: .palette))
        XCTAssertEqual(TipRouting.focusAction(groupChanged: true, tabChanged: true, multiGroup: true), "focus")
        XCTAssertNil(TipRouting.focusAction(groupChanged: true, tabChanged: true, multiGroup: false))
        XCTAssertEqual(TipRouting.focusAction(groupChanged: false, tabChanged: true, multiGroup: true), "tab")
        XCTAssertNil(TipRouting.focusAction(groupChanged: false, tabChanged: false, multiGroup: true))
        XCTAssertEqual(TipRouting.source(of: .keyDown), .key)
        XCTAssertEqual(TipRouting.source(of: .leftMouseUp), .mouse)
        XCTAssertNil(TipRouting.source(of: nil))
    }

    func makeApp(_ suite: String, off: Bool) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        if off { d.set(TipsBridge.withOff(nil, off: true), forKey: TipsBridge.storeKey) }
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testTipsGateRespectsCcmTipsPref() {
        let on = makeApp("tips.wire.on", off: false)
        for _ in 0..<3 { on.recordTip("split", .mouse) }
        XCTAssertEqual(on.settings.tips.current, "split")
        on.recordTip("split", .key)
        XCTAssertNil(on.settings.tips.current)

        let off = makeApp("tips.wire.off", off: true)
        for _ in 0..<5 { off.recordTip("split", .mouse) }
        XCTAssertNil(off.settings.tips.current)
    }

    func testPerformViaKeyRetiresTipAndRunsCommand() {
        let app = makeApp("tips.wire.perform", off: false)
        for _ in 0..<3 { app.recordTip("newTab", .mouse) }
        XCTAssertEqual(app.settings.tips.current, "newTab")
        app.perform(.zoomIn, via: .key)
        XCTAssertEqual(app.settings.tips.current, "newTab")
        app.perform(.newShell, via: .key)
        XCTAssertNil(app.settings.tips.current)
        XCTAssertFalse(app.workspace.layout.isEmpty)
    }

    func testAnswerNextWithEmptyInboxIsNoop() {
        let app = makeApp("tips.wire.answer", off: false)
        app.perform(.answerNext)
        XCTAssertNil(app.inbox.selectedId)
    }
}
