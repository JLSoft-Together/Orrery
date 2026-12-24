import AppKit
import FeatureSettings
import OrreryBridge
import OrreryUI
import Router
import XCTest
@testable import AppShell

private final class FakeCapture: NSResponder, KeyCapturing {
    var capturesKeys = true
}

@MainActor
final class SettingsRouteTests: XCTestCase {
    private func app() -> AppModel {
        let d = UserDefaults(suiteName: "route-\(UUID().uuidString)")!
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testSettingsCommandOpensPageAndTogglesBack() {
        let a = app()
        a.page = .inbox
        a.perform(.settings)
        XCTAssertEqual(a.page, .settings)
        XCTAssertTrue(a.settingsOpen)
        XCTAssertEqual(a.settingsReturn, .inbox)
        a.perform(.settings)
        XCTAssertEqual(a.page, .inbox)
    }

    func testCommandRouterSettingsReachesPage() {
        let a = app()
        let router = CommandRouter(perform: { a.perform($0) })
        XCTAssertTrue(router.dispatch("settings"))
        XCTAssertEqual(a.page, .settings)
    }

    func testOpenClosesOverlayAndEscapeReturns() {
        let a = app()
        a.overlay = .commands
        a.openSettings()
        XCTAssertNil(a.overlay)
        a.settings.query = "tele"
        a.settingsEscape()
        XCTAssertEqual(a.page, .settings)
        XCTAssertEqual(a.settings.query, "")
        a.settingsEscape()
        XCTAssertEqual(a.page, .workspace)
        a.settingsEscape()
        XCTAssertEqual(a.page, .workspace)
    }

    func testConnectSheetOpensOutsideSettingsFromPaletteAndDevices() {
        let a = app()
        a.page = .inbox
        let items = a.commandItems()
        items.first { $0.id == "connect.phone" }?.run()
        XCTAssertEqual(a.settings.dialog, .pairPhone)
        XCTAssertEqual(a.page, .inbox)
        items.first { $0.id == "connect.telegram" }?.run()
        XCTAssertEqual(a.settings.dialog, .telegram)
        XCTAssertFalse(a.settings.pairSheet.isOpen)
        a.settings.closeDialog()
        XCTAssertFalse(a.settings.teleSheet.isOpen)
        a.devices.onConnectPhone?()
        XCTAssertEqual(a.settings.dialog, .pairPhone)
    }

    func testEscapeDropsAConfirmBeforeLeaving() {
        let a = app()
        a.openSettings("remote")
        a.settings.remote.ask(.revokeAll)
        a.settingsEscape()
        XCTAssertNil(a.settings.remote.asking)
        XCTAssertEqual(a.page, .settings)
        a.settingsEscape()
        XCTAssertNotEqual(a.page, .settings)
    }

    func testDeepLinkOldIdLandsOnNewGroup() {
        let a = app()
        a.openSettings("telegram")
        XCTAssertEqual(a.page, .settings)
        XCTAssertEqual(a.settings.page, .telegram)
        XCTAssertEqual(a.settings.flash, "telegram")
        a.openSettings("disk")
        XCTAssertEqual(a.settings.page, .about)
        a.closeSettings()
        a.showHelp()
        XCTAssertEqual(a.page, .settings)
        XCTAssertEqual(a.settings.page, .about)
    }

    func testOpenTwiceKeepsReturnPage() {
        let a = app()
        a.orbitEnabled = true
        a.page = .orbit
        a.openSettings()
        a.openSettings("notify")
        XCTAssertEqual(a.settingsReturn, .orbit)
        a.closeSettings()
        XCTAssertEqual(a.page, .orbit)
    }

    func testEscapeKeyGoesBackOnlyWhenSafe() {
        let esc: (KeyContext) -> KeyDecision = { KeyRouter.decide(nil, keyCode: 53, ctx: $0, menuChords: []) }
        XCTAssertEqual(esc(KeyContext(settingsOpen: true)), .settingsBack)
        XCTAssertEqual(esc(KeyContext(capturing: true, settingsOpen: true)), .pass)
        XCTAssertEqual(esc(KeyContext(modalOpen: true, settingsOpen: true)), .pass)
        XCTAssertEqual(esc(KeyContext(toastOpen: true, settingsOpen: true)), .dismissToast)
        XCTAssertEqual(esc(KeyContext()), .pass)
        let shiftEsc = KeyRouter.decide(Shortcut("⎋", .shift), keyCode: 53, ctx: KeyContext(settingsOpen: true), menuChords: [])
        XCTAssertNotEqual(shiftEsc, .settingsBack)
    }

    func testChordCaptureCountsAsCapturing() {
        let c = FakeCapture()
        XCTAssertTrue(KeyFocus.capturing(c))
        c.capturesKeys = false
        XCTAssertFalse(KeyFocus.capturing(c))
        let ctx = KeyContext(capturing: true, settingsOpen: true)
        XCTAssertEqual(KeyRouter.decide(Shortcut("k", .command), keyCode: 40, ctx: ctx, menuChords: []), .pass)
    }

    func testLanguageChangeRelocalizesSettingsPage() {
        let a = app()
        a.openSettings()
        let before = a.languageRevision
        a.settings.language = .vi
        XCTAssertEqual(a.languageRevision, before + 1)
        XCTAssertEqual(a.windowTitle, "Orrery: Cài đặt")
        a.settings.language = .en
        XCTAssertEqual(a.windowTitle, "Orrery: Settings")
        XCTAssertEqual(a.page, .settings)
        a.settings.language = .system
    }
}
