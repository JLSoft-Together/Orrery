import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SetupSceneTests: XCTestCase {
    private static let now = Date(timeIntervalSince1970: 1_765_803_600)

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func model(_ page: SettingsPage, _ extra: [String: JSONValue] = [:]) async -> SettingsModel {
        let d = SnapDefaults.make("scene-setup")
        let m = SettingsModel(theme: ThemeStore(defaults: d, override: ThemeId.orreryDark.rawValue), defaults: d)
        m.hub = ChannelHub(channels: FakeChannels(SettingsFixtures.replies.merging(extra) { _, b in b }))
        m.remote.now = { Self.now }
        m.telegram.now = { Self.now }
        m.page = page
        await m.refreshPage()
        return m
    }

    private func spec(_ id: String, _ height: Int) -> SceneSpec {
        SceneSpec(id: id, width: 800, height: height, themes: [.orreryLight, .orreryDark])
    }

    func testAccounts() async {
        await SceneHarness.run(spec("setup-accounts", 620)) { _, _ in
            let m = await model(.agents)
            m.hub?.emit(ChannelEvent(name: "ccm:accounts-login", payload: .object(["provider": .string("claude"), "id": .string("n"), "state": .string("waiting")])))
            m.accounts.askRemove("claude", "c2")
            return SetGroup(L.s("settings.page.accounts")) { AccountsSection(model: m) }.padding(Space.xl)
        }
    }

    func testGitHub() async {
        await SceneHarness.run(spec("setup-github", 260)) { _, _ in
            let m = await model(.agents)
            return SetGroup(L.s("set.int.github")) { IntegrationsSection(model: m) }.padding(Space.xl)
        }
    }

    private func sheetSpec(_ id: String, _ height: Int) -> SceneSpec {
        SceneSpec(id: id, longText: true, width: 800, height: height, themes: [.orreryLight, .orreryDark])
    }

    func testRemotePage() async {
        await SceneHarness.run(sheetSpec("remote-page", 720)) { _, _ in
            let m = await model(.remote)
            return SettingsContent(model: m)
        }
    }

    func testRemoteAwayAndShare() async {
        for tab in ["away", "share", "security"] {
            await SceneHarness.run(spec("remote-\(tab)", 720)) { _, _ in
                let m = await model(.remote)
                m.setTab(tab)
                return SettingsContent(model: m)
            }
        }
    }

    func testTelegramPage() async {
        for tab in ["bot", "times", "routes", "templates"] {
            await SceneHarness.run(sheetSpec("telegram-\(tab)", 720)) { _, _ in
                let m = await model(.telegram, ["ccm:telegram-state": pageState()])
                m.setTab(tab)
                return SettingsContent(model: m)
            }
        }
    }

    func testTelegramPageNoBot() async {
        await SceneHarness.run(spec("telegram-nobot", 420)) { _, _ in
            let m = await model(.telegram, ["ccm:telegram-state": .object(["configured": .bool(false)])])
            return SettingsContent(model: m)
        }
    }

    func testAgentsNotifyAppearanceTabs() async {
        let pages: [(SettingsPage, [String])] = [(.agents, ["session", "accounts", "hooks"]), (.notify, ["events", "quiet", "remind", "push"]), (.appearance, ["theme", "layout"])]
        for (page, tabs) in pages {
            for tab in tabs {
                await SceneHarness.run(sheetSpec("tab-\(page.id)-\(tab)", 720)) { _, _ in
                    let m = await model(page)
                    m.setTab(tab)
                    return SettingsContent(model: m)
                }
            }
        }
    }

    func testNarrowTabBar() async {
        await SceneHarness.run(SceneSpec(id: "tab-narrow", longText: true, width: 420, height: 320, themes: [.orreryDark])) { _, _ in
            let m = await model(.telegram, ["ccm:telegram-state": pageState()])
            return SettingsContent(model: m)
        }
    }

    private func pageState() -> JSONValue {
        .object([
            "configured": .bool(true), "bot": .string("DemoBot"), "enabled": .bool(true), "receiving": .bool(true), "owner": .object(["name": .string("Demo")]),
            "routes": .array([.object(["project": .string("/work/demo"), "chatId": .string("-100"), "threadId": .number(7), "broken": .bool(false)])]),
            "quiet": .object(["enabled": .bool(true), "from": .string("22:00"), "to": .string("07:00")]),
            "summary": .object(["enabled": .bool(true), "at": .string("21:00")]),
            "brief": .object(["morning": .bool(true), "hours": .number(2)]),
            "templates": .array([.object(["id": .string("t1"), "label": .string("Go"), "text": .string("Continue")])]),
        ])
    }

    func testRemotePageNothingPaired() async {
        let extra: [String: JSONValue] = ["ccm:remote-status": .object(["enabled": .bool(false), "devices": .array([])])]
        await SceneHarness.run(spec("remote-page-empty", 720)) { _, _ in
            let m = await model(.remote, extra)
            return SettingsContent(model: m)
        }
    }

    private func pairScene(_ id: String, _ extra: [String: JSONValue] = [:], height: Int = 640, _ act: @escaping @MainActor (PairSheetModel) async -> Void = { _ in }) async {
        let start: JSONValue = .object(["qr": .string("FAKE-QR-FOR-SNAPSHOT"), "exp": .number(Self.now.timeIntervalSince1970 + 600)])
        let base: [String: JSONValue] = [
            "ccm:remote-pair-start": start, "ccm:remote-pair-cancel": .bool(true), "ccm:remote-relay-status": .object(["state": .string("none")]),
        ]
        await SceneHarness.run(sheetSpec(id, height)) { _, _ in
            let m = await model(.general, base.merging(extra) { _, b in b })
            await m.pairSheet.open()
            await m.pairSheet.pairing.settle()
            await act(m.pairSheet)
            await m.pairSheet.pairing.settle()
            return PairPhoneSheet(sheet: m.pairSheet, dismiss: {})
        }
    }

    func testPairSheetCode() async {
        await pairScene("pair-code") { $0.aboutOpen = true }
    }

    func testPairSheetAccessOff() async {
        await pairScene("pair-enable", ["ccm:remote-status": .object(["enabled": .bool(false), "devices": .array([])])])
    }

    func testPairSheetNoApp() async {
        let install: JSONValue = .object(["ok": .bool(true), "page": .string("/apk"), "port": .number(4321), "addresses": .array([.string("192.168.1.5")]), "exp": .number(Self.now.timeIntervalSince1970 + 600)])
        await pairScene("pair-noapp", ["ccm:remote-install": install]) { await $0.select(.noApp) }
    }

    func testPairSheetNoApk() async {
        await pairScene("pair-noapk", ["ccm:remote-install": .object(["ok": .bool(false), "error": .string("apk")])]) { await $0.select(.noApp) }
    }

    func testPairSheetPickAccount() async {
        let pick: JSONValue = .object(["ok": .bool(false), "code": .string("pick_account"), "accounts": .array([
            .object(["id": .string("a1"), "name": .string("Demo")]), .object(["id": .string("a2"), "name": .string("Studio")]),
        ])])
        await pairScene("pair-accounts", ["ccm:remote-relay-quick": pick]) {
            $0.askAway()
            await $0.confirmAway()
        }
    }

    func testPairSheetAskAway() async {
        await pairScene("pair-ask-away") { $0.askAway() }
    }

    func testPairSheetPaired() async {
        await pairScene("pair-done") { sheet in
            sheet.pairing.seen(.object(["devices": .array([.object(["deviceId": .string("n"), "name": .string("Pixel 9"), "pairedAt": .number(5)])])]))
        }
    }

    private func teleState(configured: Bool, owner: Bool = false, code: Bool = false, receiving: Bool = false) -> JSONValue {
        .object([
            "configured": .bool(configured), "bot": .string("DemoBot"), "enabled": .bool(true), "receiving": .bool(receiving),
            "owner": owner ? .object(["name": .string("Demo")]) : .null,
            "pairCode": code ? .string("000000") : .null, "pairUntil": code ? .number((Self.now.timeIntervalSince1970 + 240) * 1000) : .null,
            "routes": .array(owner ? [.object(["project": .string("/work/demo"), "chatId": .string("-100"), "threadId": .number(7), "broken": .bool(false)])] : []),
        ])
    }

    private func teleScene(_ id: String, _ state: JSONValue, height: Int = 560, _ act: @escaping @MainActor (SettingsModel) async -> Void = { _ in }) async {
        await SceneHarness.run(sheetSpec(id, height)) { _, _ in
            let m = await model(.general, ["ccm:telegram-state": state, "ccm:telegram-check-token": .object(["ok": .bool(true), "bot": .string("demo_bot")])])
            m.doors.readClipboard = { "1234567890:FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE" }
            await m.teleSheet.open()
            await act(m)
            return TelegramSheet(model: m, sheet: m.teleSheet, dismiss: {})
        }
    }

    func testTelegramWaiting() async {
        await teleScene("tele-token", teleState(configured: false))
    }

    func testTelegramFound() async {
        await teleScene("tele-found", teleState(configured: false)) { await $0.teleSheet.windowFocused() }
    }

    func testTelegramStart() async {
        await teleScene("tele-start", teleState(configured: true, code: true))
    }

    func testTelegramDone() async {
        await teleScene("tele-done", teleState(configured: true, owner: true, receiving: true))
    }

    func testPhones() async {
        await SceneHarness.run(spec("setup-phones", 900)) { _, _ in
            let m = await model(.remote)
            return SetGroup(L.s("set2.group.remote")) { RemoteSection(model: m) }.padding(Space.xl)
        }
    }

    func testRemoteExtras() async {
        let status: JSONValue = .object([
            "enabled": .bool(true), "running": .bool(true), "relayRegistered": .bool(true),
            "devices": .array([.object([
                "deviceId": .string("p1"), "name": .string("Demo phone"), "push": .string("fcm"), "pushOn": .bool(true),
                "pushContent": .bool(true), "pushContentPhone": .bool(true), "pushContentReady": .bool(true),
            ])]),
        ])
        let extra: [String: JSONValue] = [
            "ccm:remote-status": status,
            "ccm:remote-push-status": .object(["configured": .bool(true), "tokens": .number(1), "projectId": .string("demo")]),
            "ccm:remote-relay-status": .object(["state": .string("ready"), "url": .string("https://relay.example.dev"), "account": .string("Demo")]),
            "ccm:remote-guest": .object(["ok": .bool(true), "links": .array([.object([
                "id": .string("g1"), "panes": .array([.string("k1")]), "exp": .number(Self.now.timeIntervalSince1970 + 3600), "used": .bool(false), "live": .bool(true),
            ])])]),
            "ccm:run-sessions": .array([.object([
                "id": .string("s1"),
                "apk": .object(["path": .string("/work/demo/build/outputs/demo.apk"), "applicationId": .string("dev.example.demo"), "variant": .string("release")]),
            ])]),
        ]
        await SceneHarness.run(spec("setup-remote-extras", 1150)) { _, _ in
            let m = await model(.remote, extra)
            m.remote.sharePanes = { [SharePane(key: "k1", agent: "claude", title: "demo")] }
            return VStack(alignment: .leading, spacing: Space.lg) {
                RemoteAwayGroups(model: m)
                RemoteShareGroups(model: m)
            }.padding(Space.xl)
        }
    }

    func testTelegramExtras() async {
        let state: JSONValue = .object([
            "configured": .bool(true),
            "quiet": .object(["enabled": .bool(true), "from": .string("22:00"), "to": .string("07:00")]),
            "summary": .object(["enabled": .bool(true), "at": .string("21:00")]),
            "brief": .object(["morning": .bool(true), "hours": .number(2)]),
            "templates": .array([.object(["id": .string("t1"), "label": .string("Go"), "text": .string("Continue")])]),
        ])
        await SceneHarness.run(spec("setup-telegram-extras", 620)) { _, _ in
            let m = await model(.telegram, ["ccm:telegram-state": state])
            return SetGroup(L.s("set.tele.title")) { TelegramExtras(model: m) }.padding(Space.xl)
        }
    }

    func testRaiseConfirm() async {
        await SceneHarness.run(spec("setup-phone-raise", 700)) { _, _ in
            let m = await model(.remote)
            await m.remote.setRole(m.remote.phones[1], .full)
            return SettingsContent(model: m)
        }
    }
}
