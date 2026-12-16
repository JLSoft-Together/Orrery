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

    func testAliasesMatchWin() {
        XCTAssertEqual(SettingsPage.parse("github"), .integrations)
        XCTAssertEqual(SettingsPage.parse("deepseek"), .integrations)
        XCTAssertEqual(SettingsPage.parse("help"), .about)
        XCTAssertEqual(SettingsPage.parse("phone"), .remote)
        XCTAssertEqual(SettingsPage.parse("editor"), .workspace)
        XCTAssertEqual(SettingsRegistry.index.first { $0.id == "github" }?.page, .integrations)
    }

    func testLockRuleMatchesCoreVm() {
        XCTAssertNil(SettingsGate.lock(.remote, .mac))
        let remote = SettingsGate.lock(.remote, off)
        XCTAssertEqual(remote?.reasonKey, "v117set.lock.remote.reason")
        XCTAssertEqual(remote?.actionKey, "v117set.lock.openGeneral")
        XCTAssertEqual(remote?.target, .general)
        XCTAssertEqual(SettingsGate.lock(.devices, off)?.reasonKey, "v117set.lock.devices.reason")
        XCTAssertNil(SettingsGate.lock(.general, off))
        let onlyDevices = SettingsEnv(remote: false, devices: true)
        XCTAssertNil(SettingsGate.lock(.devices, onlyDevices))
        XCTAssertNotNil(SettingsGate.lock(.remote, onlyDevices))
        XCTAssertNil(SettingsGate.lock(.devices, SettingsEnv(remote: true, devices: false)))
    }

    func testHitsFilterLockedPages() {
        let all = SettingsRegistry.index
        XCTAssertEqual(SettingsGate.hits(all, .mac).count, all.count)
        let kept = SettingsGate.hits(all, off)
        XCTAssertTrue(kept.allSatisfy { $0.page != .remote && $0.page != .devices })
        XCTAssertLessThan(kept.count, all.count)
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
        m.select(.data)
        XCTAssertEqual(d.string(forKey: "ccm.settings.page"), "data")
        XCTAssertEqual(model(d).page, .data)
        d.set("github", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .integrations)
        d.set("zzz", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d).page, .general)
        d.set("remote", forKey: "ccm.settings.page")
        XCTAssertEqual(model(d, env: off).page, .general)
        XCTAssertEqual(SettingsGate.load(nil, .mac), .general)
    }

    func testLockedModelPage() {
        let m = model(defaults(), env: off)
        m.select(.remote)
        XCTAssertEqual(m.lock?.target, .general)
        XCTAssertTrue(m.isLocked(.devices))
        XCTAssertFalse(m.isLocked(.about))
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
