import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsPagesTests: XCTestCase {
    private func model(_ hub: ChannelHub? = nil) -> SettingsModel {
        let d = UserDefaults(suiteName: "sp-\(UUID().uuidString)")!
        let m = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        m.hub = hub
        return m
    }

    private func fixtureHub() -> (ChannelHub, FakeChannels) {
        let fake = FakeChannels(SettingsFixtures.replies)
        return (ChannelHub(channels: fake), fake)
    }

    func testTenPagesAndAliases() {
        XCTAssertEqual(SettingsPage.allCases.count, 10)
        XCTAssertEqual(SettingsPage.parse("help"), .about)
        XCTAssertEqual(SettingsPage.parse("telegram"), .telegram)
        XCTAssertEqual(SettingsPage.parse("disk"), .about)
        XCTAssertEqual(SettingsPage.parse("github"), .agents)
        XCTAssertEqual(SettingsPage.parse("workspace"), .agents)
        XCTAssertEqual(SettingsPage.parse("editor"), .terminal)
        XCTAssertEqual(SettingsPage.parse("general"), .general)
        XCTAssertEqual(SettingsPage.parse("shortcuts"), .shortcuts)
        XCTAssertNil(SettingsPage.parse("office"))
        XCTAssertEqual(SettingsPage.help, .about)
    }

    func testRegistryPagesAndKeys() {
        let ids = SettingsRegistry.index.map(\.id)
        XCTAssertEqual(Set(ids).count, ids.count)
        XCTAssertTrue(SettingsRegistry.index.allSatisfy { !$0.labelKey.isEmpty && !$0.words.isEmpty })
        XCTAssertTrue(Set(SettingsRegistry.index.map(\.page)).isSubset(of: Set(SettingsPage.allCases)))
    }

    func testFoldVietnamese() {
        XCTAssertEqual(SettingsRegistry.fold("Quỹ Đạo"), "quy dao")
        XCTAssertEqual(SettingsRegistry.fold("đăng nhập"), "dang nhap")
        XCTAssertTrue(SettingsRegistry.matches("dao quy", SettingsRegistry.fold("Quỹ đạo")))
        XCTAssertFalse(SettingsRegistry.matches("orbit", SettingsRegistry.fold("Quỹ đạo")))
    }

    func testSearchFoldsAndFinds() {
        let label: (String) -> String = { $0 == "set.general.login" ? "Mở cùng hệ điều hành" : $0 }
        let a = SettingsRegistry.search("hệ điều hành", label: label).map(\.id)
        let b = SettingsRegistry.search("he dieu hanh", label: label).map(\.id)
        XCTAssertEqual(a, b)
        XCTAssertEqual(a.first, "loginItem")
        XCTAssertTrue(SettingsRegistry.search("  ", label: label).isEmpty)
        XCTAssertTrue(SettingsRegistry.search("đăng nhập", label: label).map(\.id).contains("accounts"))
        XCTAssertTrue(SettingsRegistry.search("zzzzqq", label: label).isEmpty)
    }

    func testJumpSelectsPageAndFlashesThenClears() async {
        let m = model()
        let entry = SettingsRegistry.index.first { $0.id == "telegram" }!
        m.query = "tele"
        m.jump(entry)
        XCTAssertEqual(m.page, .telegram)
        XCTAssertEqual(m.flash, "telegram")
        XCTAssertEqual(m.query, "")
        let deadline = Date().addingTimeInterval(4)
        while m.flash != nil, Date() < deadline { try? await Task.sleep(for: .milliseconds(50)) }
        XCTAssertNil(m.flash)
    }

    func testPrefsDefaultsAndPersist() {
        let d = UserDefaults(suiteName: "sp-\(UUID().uuidString)")!
        let m = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        XCTAssertTrue(m.clashToast)
        XCTAssertTrue(m.queueAutoFill)
        m.clashToast = false
        m.queueAutoFill = false
        XCTAssertEqual(d.object(forKey: "ccm.mac.clashToast.v1") as? Bool, false)
        XCTAssertEqual(d.object(forKey: "ccm.mac.queueAutoFill.v1") as? Bool, false)
        let again = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        XCTAssertFalse(again.clashToast)
        XCTAssertFalse(again.queueAutoFill)
    }

    func testParsers() {
        let r = SettingsFixtures.replies
        XCTAssertEqual(TeleState(r["ccm:telegram-state"]).owner, "Demo")
        XCTAssertEqual(TeleState(r["ccm:telegram-state"]).step, .ready)
        XCTAssertEqual(TeleState(nil).step, .token)
        let devs = PairedDevice.list(r["ccm:remote-status"])
        XCTAssertEqual(devs.map(\.id), ["p1", "m2"])
        XCTAssertEqual(devs.map(\.role), ["full", "view"])
        XCTAssertEqual(devs.map(\.connected), [true, false])
        XCTAssertEqual(RemoteStatus(r["ccm:remote-status"]).addressText, "192.168.1.20 : 4437")
        let acc = AccountBlock.list(r["ccm:accounts-list"], now: Date()).first { $0.provider == "claude" }
        XCTAssertEqual(acc?.rows.first?.id, "system")
        XCTAssertEqual(acc?.rows.count, 3)
        XCTAssertEqual(GitHubRow.list(r["ccm:gh-accounts"]).first?.login, "demo-dev")
        XCTAssertEqual(DeviceSnapshot(r["ccm:dev-snapshot"]).devices.count, 2)
        XCTAssertTrue(DeviceSnapshot(r["ccm:dev-snapshot"]).agentInput)
        XCTAssertFalse(DeviceSnapshot(.object(["agentInput": .bool(false)])).agentInput)
        XCTAssertEqual(AgentPlace.list(r["ccm:agentdata-state"]).count, 2)
        XCTAssertEqual(UpdateInfo(r["ccm:update-state"]).current, "0.120.0")
        XCTAssertTrue(UpdateInfo(r["ccm:update-state"]).checked)
        XCTAssertEqual(CaptureInfo(r["ccm:capture-get"]).dir, "-")
    }

    func testDeviceInputSwitchIsStoredByTheCore() async {
        let (hub, fake) = fixtureHub()
        let m = model(hub)
        fake.set("ccm:dev-agent-input", .object(["ok": .bool(true)]))
        fake.set("ccm:dev-snapshot", .object(["devices": .array([]), "agentInput": .bool(false)]))
        await m.channels.act("ccm:dev-agent-input", [.bool(false)], then: .refetch("ccm:dev-snapshot"))
        XCTAssertEqual(fake.calls.filter { $0.0 == "ccm:dev-agent-input" }.map(\.1), [[.bool(false)]])
        XCTAssertFalse(DeviceSnapshot(m.channels.value("ccm:dev-snapshot")).agentInput)
        XCTAssertNil(m.channels.noteKey)
    }

    func testStoreRefreshLoadsPageChannels() async {
        let (hub, fake) = fixtureHub()
        let m = model(hub)
        m.page = .about
        await m.refreshPage()
        for ch in SettingsChannelStore.channels(for: .about) {
            XCTAssertNotNil(m.channels.value(ch), ch)
            XCTAssertEqual(fake.called(ch), 1)
        }
    }

    func testNotPortedAndOfflineBecomeFailedLoad() async {
        let m = model(ChannelHub(channels: MissingChannels()))
        m.page = .remote
        await m.refreshPage()
        XCTAssertEqual(m.channels.load("ccm:remote-status").error, .notPorted("ccm:remote-status"))
        let off = model()
        off.page = .telegram
        await off.refreshPage()
        XCTAssertEqual(off.channels.load("ccm:telegram-state").error, .offline)
    }

    func testActRefetchAndError() async {
        let (hub, fake) = fixtureHub()
        fake.set("ccm:remote-revoke", .object(["ok": .bool(true)]))
        let m = model(hub)
        await m.channels.act("ccm:remote-revoke", [.string("p1")], then: .refetch("ccm:remote-status"))
        XCTAssertEqual(fake.called("ccm:remote-revoke"), 1)
        XCTAssertEqual(fake.called("ccm:remote-status"), 1)
        XCTAssertNil(m.channels.busy)
        XCTAssertNil(m.channels.noteKey)
        fake.set("ccm:backup-export", .object(["ok": .bool(false)]))
        await m.channels.act("ccm:backup-export", [], then: .note)
        XCTAssertEqual(m.channels.noteKey, "set.actionFailed")
        await m.channels.act("ccm:telegram-test", [], then: .note)
        XCTAssertEqual(m.channels.error, .notPorted("ccm:telegram-test"))
    }

    func testLoginItemClosureWinsOverChannel() async {
        let (hub, fake) = fixtureHub()
        let m = model(hub)
        var stored = false
        m.loginItem = (get: { stored }, set: { stored = $0; return $0 })
        await m.setLogin(true)
        XCTAssertTrue(stored)
        XCTAssertEqual(m.loginState, true)
        XCTAssertEqual(fake.called("ccm:login-item"), 0)
        m.loginItem = nil
        await m.setLogin(true)
        XCTAssertEqual(fake.called("ccm:login-item"), 1)
        XCTAssertEqual(fake.calls.last?.1, [.bool(true)])
    }

    func testLoginReadSendsNullArg() {
        XCTAssertEqual(SettingsChannelStore.readArgs("ccm:login-item"), [.null])
        XCTAssertEqual(SettingsChannelStore.readArgs("ccm:awake-state"), [])
    }
}
