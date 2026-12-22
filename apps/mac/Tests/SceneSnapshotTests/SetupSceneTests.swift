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
            let m = await model(.connect)
            return SetGroup(L.s("set2.advanced")) { IntegrationsSection(model: m) }.padding(Space.xl)
        }
    }

    func testTelegramPairing() async {
        let state: JSONValue = .object([
            "configured": .bool(true), "bot": .string("DemoBot"), "enabled": .bool(true), "owner": .null,
            "pairCode": .string("000000"), "pairUntil": .number((Self.now.timeIntervalSince1970 + 240) * 1000),
            "routes": .array([.object(["project": .string("/work/demo"), "chatId": .string("-100"), "threadId": .number(7), "broken": .bool(false)])]),
        ])
        await SceneHarness.run(spec("setup-telegram", 680)) { _, _ in
            let m = await model(.connect, ["ccm:telegram-state": state])
            return SetGroup(L.s("set.tele.title")) { TelegramSection(model: m) }.padding(Space.xl)
        }
    }

    func testPhones() async {
        let start: JSONValue = .object(["qr": .string("FAKE-QR-FOR-SNAPSHOT"), "exp": .number(Self.now.timeIntervalSince1970 + 600)])
        await SceneHarness.run(spec("setup-phones", 1300)) { _, _ in
            let m = await model(.connect, ["ccm:remote-pair-start": start])
            m.remote.startPairing()
            await m.remote.pairing.settle()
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
            let m = await model(.connect, extra)
            m.remote.sharePanes = { [SharePane(key: "k1", agent: "claude", title: "demo")] }
            return VStack(alignment: .leading, spacing: Space.lg) { RemoteExtraGroups(model: m) }.padding(Space.xl)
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
            let m = await model(.connect, ["ccm:telegram-state": state])
            return SetGroup(L.s("set.tele.title")) { TelegramExtras(model: m) }.padding(Space.xl)
        }
    }

    func testRaiseConfirm() async {
        await SceneHarness.run(spec("setup-phone-raise", 700)) { _, _ in
            let m = await model(.connect)
            await m.remote.setRole(m.remote.phones[1], .full)
            return SettingsContent(model: m)
        }
    }
}
