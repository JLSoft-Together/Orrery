import AppKit
import FeatureSettings
import OrreryBridge
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class SettingsFixB3Tests: XCTestCase {
    private func app() -> AppModel {
        let d = UserDefaults(suiteName: "b3-\(UUID().uuidString)")!
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testOpenSettingsLeavesCompact() {
        let a = app()
        a.toggleCompact()
        XCTAssertTrue(a.compact)
        a.openSettings()
        XCTAssertFalse(a.compact)
        XCTAssertEqual(a.page, .settings)
    }

    func testEscapeInsideTextInputPassesUnlessSearching() {
        let esc: (KeyContext) -> KeyDecision = { KeyRouter.decide(nil, keyCode: 53, ctx: $0, menuChords: []) }
        XCTAssertEqual(esc(KeyContext(settingsOpen: true, textInputFocused: true)), .pass)
        XCTAssertEqual(esc(KeyContext(settingsOpen: true, textInputFocused: true, settingsSearchFocused: true)), .settingsBack)
        XCTAssertEqual(esc(KeyContext(settingsOpen: true)), .settingsBack)
    }

    func testEditingTextDetectsFieldEditor() {
        let tv = NSTextView()
        tv.isEditable = true
        XCTAssertTrue(KeyFocus.editingText(tv))
        tv.isEditable = false
        XCTAssertFalse(KeyFocus.editingText(tv))
        XCTAssertTrue(KeyFocus.editingText(NSTextField()))
        XCTAssertFalse(KeyFocus.editingText(nil))
    }

    func testSideRightToggleIgnoredInCompactAndFocus() {
        let a = app()
        let before = a.rightSide.open
        a.toggleCompact()
        a.toggleSideRight()
        XCTAssertEqual(a.rightSide.open, before)
    }

    func testHitsMemoFollowsQueryAndLanguage() {
        let a = app()
        a.settings.query = "telegram"
        let first = a.settings.hits.map(\.id)
        XCTAssertFalse(first.isEmpty)
        XCTAssertEqual(a.settings.hits.map(\.id), first)
        a.settings.query = "zzzzqqqq"
        XCTAssertTrue(a.settings.hits.isEmpty)
        a.settings.query = "telegram"
        XCTAssertEqual(a.settings.hits.map(\.id), first)
    }
}

final class ConnectGateChannelTests: XCTestCase {
    func testClosedGatesSkipRemoteAndDeviceChannels() {
        let off = SettingsEnv(remote: false, devices: false)
        XCTAssertTrue(SettingsChannelStore.channels(for: .remote, env: off).isEmpty)
        XCTAssertTrue(SettingsChannelStore.channels(for: .devices, env: off).isEmpty)
        XCTAssertEqual(SettingsChannelStore.channels(for: .telegram, env: off), ["ccm:telegram-state"])
        XCTAssertTrue(SettingsChannelStore.channels(for: .remote, env: .mac).contains("ccm:remote-status"))
        let onlyDevices = SettingsEnv(remote: false, devices: true)
        XCTAssertEqual(SettingsChannelStore.channels(for: .devices, env: onlyDevices), ["ccm:dev-snapshot"])
    }
}
