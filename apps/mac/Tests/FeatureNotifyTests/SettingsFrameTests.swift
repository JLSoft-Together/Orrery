import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsFrameTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "sf-\(UUID().uuidString)")! }

    private func model(_ d: UserDefaults, env: SettingsEnv = .mac) -> SettingsModel {
        SettingsModel(theme: ThemeStore(defaults: d), env: env, defaults: d)
    }

    private let off = SettingsEnv(remote: false, devices: false)

    func testOldPageIdsMapToNewGroups() {
        let map: [String: SettingsPage] = [
            "general": .general, "appearance": .appearance, "workspace": .agents, "editor": .terminal,
            "notify": .notify, "reminders": .notify, "telegram": .telegram, "phone": .remote, "connect": .remote,
            "remote": .remote, "devices": .devices, "accounts": .agents, "integrations": .agents,
            "github": .agents, "deepseek": .agents, "data": .about, "access": .about, "disk": .about,
            "backup": .about, "about": .about, "help": .about, "shortcuts": .shortcuts,
        ]
        for (old, new) in map { XCTAssertEqual(SettingsPage.parse(old), new, old) }
        XCTAssertEqual(SettingsRegistry.entry("github")?.page, .agents)
    }

    func testGateLockRuleMatchesCoreVm() {
        XCTAssertNil(SettingsGate.lock(.remote, .mac))
        let remote = SettingsGate.lock(.remote, off)
        XCTAssertEqual(remote?.reasonKey, "v117set.lock.remote.reason")
        XCTAssertEqual(remote?.actionKey, "v117set.lock.openGeneral")
        XCTAssertEqual(remote?.target, .general)
        XCTAssertEqual(SettingsGate.lock(.devices, off)?.reasonKey, "v117set.lock.devices.reason")
        let onlyDevices = SettingsEnv(remote: false, devices: true)
        XCTAssertNil(SettingsGate.lock(.devices, onlyDevices))
        XCTAssertNotNil(SettingsGate.lock(.remote, onlyDevices))
        XCTAssertNil(SettingsGate.lock(.devices, SettingsEnv(remote: true, devices: false)))
    }

    func testHitsFilterGatedEntries() {
        let all = SettingsRegistry.index
        XCTAssertEqual(SettingsGate.hits(all, .mac).count, all.count)
        let kept = SettingsGate.hits(all, off)
        XCTAssertTrue(kept.allSatisfy { $0.gate == nil })
        XCTAssertEqual(all.count - kept.count, 6)
    }

    func testModelHitsAndFirstHitJump() async {
        let m = model(defaults(), env: off)
        m.query = "adb"
        XCTAssertTrue(m.hits.isEmpty)
        m.jumpFirst()
        XCTAssertEqual(m.page, .general)
        let open = model(defaults())
        open.query = "adb"
        XCTAssertEqual(open.hits.first?.id, "devices")
        open.jumpFirst()
        XCTAssertEqual(open.page, .devices)
        XCTAssertEqual(open.flash, "devices")
        XCTAssertEqual(open.query, "")
        XCTAssertEqual(SettingsGate.flashSeconds, 1.4)
        try? await Task.sleep(for: .seconds(1.6))
        XCTAssertNil(open.flash)
    }

    func testRememberedPage() {
        let d = defaults()
        let m = model(d)
        m.select(.about)
        XCTAssertEqual(d.string(forKey: "ccm.settings.page"), "about")
        XCTAssertEqual(model(d).page, .about)
        d.set("github", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .agents)
        d.set("connect", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .remote)
        d.set("data", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .about)
        d.set("zzz", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .general)
        d.set("remote", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d, env: off).page, .remote)
        XCTAssertEqual(SettingsGate.load(nil, .mac), .general)
    }

    func testLockedPagesHaveALock() {
        let m = model(defaults(), env: off)
        m.select(.remote)
        XCTAssertEqual(m.pageLock?.target, .general)
        m.select(.devices)
        XCTAssertNotNil(m.pageLock)
        m.select(.telegram)
        XCTAssertNil(m.pageLock)
        let open = model(defaults())
        open.select(.remote)
        XCTAssertNil(open.pageLock)
    }

    func testForceWebSanitizeAndToggle() {
        XCTAssertEqual(NativeRoutes.all.count, 12)
        XCTAssertEqual(NativeRoutes.sanitize(["x", "view:usage", "view:usage"]), ["view:usage"])
        let a = NativeRoutes.set([], route: "view:usage", on: true)
        let b = NativeRoutes.set(a, route: "view:inbox", on: true)
        XCTAssertEqual(b, ["view:inbox", "view:usage"])
        XCTAssertEqual(NativeRoutes.set(b, route: "view:usage", on: true), b)
        XCTAssertEqual(NativeRoutes.set(b, route: "view:inbox", on: false), ["view:usage"])
        XCTAssertEqual(NativeRoutes.set(b, route: "view:nope", on: true), b)
    }

    func testForceWebPersistsAndSanitizesOnLoad() {
        let d = defaults()
        let m = model(d)
        m.setForceWeb("view:orbit", on: true)
        XCTAssertEqual(d.stringArray(forKey: "ccm.native.forceWeb"), ["view:orbit"])
        XCTAssertEqual(model(d).forceWeb, ["view:orbit"])
        d.set(["bogus", "view:run"], forKey: "ccm.native.forceWeb")
        XCTAssertEqual(model(d).forceWeb, ["view:run"])
    }
}
