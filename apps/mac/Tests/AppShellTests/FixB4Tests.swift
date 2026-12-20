import AppKit
import XCTest
import OrreryBridge
import OrreryUI
@testable import Router
@testable import AppShell
import FeatureLaunch

@MainActor
final class FixB4Tests: XCTestCase {
    private func app(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    private func esc(_ ctx: KeyContext) -> KeyDecision {
        KeyRouter.decide(nil, keyCode: 53, ctx: ctx, menuChords: [])
    }

    func testEscapeInSettingsSearchAlwaysGoesBack() {
        XCTAssertEqual(esc(KeyContext(settingsOpen: true, textInputFocused: true, settingsSearchFocused: true)), .settingsBack)
    }

    func testEscapeInOtherSettingsFieldsPasses() {
        XCTAssertEqual(esc(KeyContext(settingsOpen: true, textInputFocused: true)), .pass)
    }

    func testSettingsEscapeClearsQueryThenCloses() {
        let a = app("fixb4.esc")
        a.openSettings()
        a.settings.query = "tele"
        a.settingsEscape()
        XCTAssertEqual(a.settings.query, "")
        XCTAssertEqual(a.page, .settings)
        a.settingsEscape()
        XCTAssertNotEqual(a.page, .settings)
    }

    func testFieldIDReadsFieldEditorDelegate() {
        let f = NSTextField()
        f.identifier = NSUserInterfaceItemIdentifier(KeyFocus.settingsSearchID)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 200, height: 40), styleMask: [.titled], backing: .buffered, defer: true)
        window.contentView?.addSubview(f)
        XCTAssertTrue(window.makeFirstResponder(f))
        let editor = f.currentEditor()
        XCTAssertNotNil(editor)
        XCTAssertEqual(KeyFocus.fieldID(editor), KeyFocus.settingsSearchID)
        XCTAssertEqual(KeyFocus.fieldID(f), KeyFocus.settingsSearchID)
        XCTAssertNil(KeyFocus.fieldID(NSTextField()))
        XCTAssertNil(KeyFocus.fieldID(nil))
    }

    func testVisibleSideTabModelSurvivesEviction() {
        let a = app("fixb4.side")
        var ids: [String] = []
        for i in 0..<ToolModelCache.sideKeep {
            let t = a.sideTab(.log, root: "/p\(i)")
            _ = a.logModel(for: t)
            a.toolModels.keepSide(t.id)
            ids.append(t.id)
        }
        let shown = a.sideTab(.log, root: "/p\(ToolModelCache.sideKeep)")
        _ = a.logModel(for: shown)
        a.toolModels.keepSide(shown.id)
        XCTAssertNotNil(a.logModel(tabId: shown.id))
        XCTAssertNil(a.logModel(tabId: ids[0]))
        XCTAssertNotNil(a.logModel(tabId: ids[1]))
        let again = a.sideTab(.log, root: "/p\(ToolModelCache.sideKeep)")
        XCTAssertNotNil(a.logModel(tabId: again.id))
    }

    func testToggleSideRightWarnsInCompact() {
        let a = app("fixb4.compact")
        a.toggleCompact()
        XCTAssertTrue(a.compact)
        XCTAssertNil(a.toast)
        a.toggleSideRight()
        XCTAssertEqual(a.toast?.title, L.s("side.blocked"))
    }

    func testConfirmDoesNotReplaceOpenOverlay() {
        let a = app("fixb5.confirm")
        a.overlay = .commands
        a.presentConfirm(ConfirmRequest(icon: .close, title: "t", message: "m", confirmTitle: "c", destructive: true) {})
        if case .commands = a.overlay {} else { XCTFail("overlay replaced") }
        XCTAssertEqual(a.toast?.title, L.s("confirm.busy"))
        a.overlay = nil
        a.presentConfirm(ConfirmRequest(icon: .close, title: "t", message: "m", confirmTitle: "c", destructive: true) {})
        if case .confirm = a.overlay {} else { XCTFail("confirm missing") }
    }

    func testSideTabIsPureAndKeepIsExplicit() {
        let a = app("fixb5.side")
        let t = a.sideTab(.log, root: "/p")
        XCTAssertTrue(a.toolModels.side.isEmpty)
        a.toolModels.keepSide(t.id)
        XCTAssertEqual(a.toolModels.side, [t.id])
    }

    func testLaunchRecordsRecentOnlyOnLocalLaunch() {
        let a = app("fixb5.launch")
        let before = a.defaults.stringArray(forKey: LaunchRecent.key)
        XCTAssertNil(before)
        a.launch(LaunchRequest(machine: "remote", cwd: "/w/x", agent: .shell, project: "/w/x"))
        XCTAssertNil(a.defaults.stringArray(forKey: LaunchRecent.key))
        a.launch(LaunchRequest(machine: MachineInfo.localId, cwd: "/w/x", agent: .shell, project: "/w/x"))
        XCTAssertEqual(a.defaults.stringArray(forKey: LaunchRecent.key), ["/w/x"])
    }

    func testPluralKeysDiffer() {
        XCTAssertNotEqual(L.f("ws.close.busy.title", 2), L.f("ws.close.busy.title.one", 1))
        XCTAssertTrue(L.f("ws.close.busy.title", 2).contains("panes"))
        XCTAssertFalse(L.f("ws.close.busy.confirm.one", 1).contains("panes"))
    }
}
