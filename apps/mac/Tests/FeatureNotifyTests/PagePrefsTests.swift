import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

final class PagePrefsTests: XCTestCase {
    private var suites: [String] = []

    override func tearDown() {
        for name in suites { UserDefaults.standard.removePersistentDomain(forName: name) }
        suites = []
        super.tearDown()
    }

    private func suite() -> UserDefaults {
        let name = "orrery.test.pageprefs.\(UUID().uuidString)"
        suites.append(name)
        return UserDefaults(suiteName: name)!
    }

    private func values(_ d: UserDefaults) throws -> [String: String] {
        let raw = try XCTUnwrap(PagePrefs.export(d))
        return try JSONDecoder().decode([String: String].self, from: Data(raw.utf8))
    }

    private func changed() -> UserDefaults {
        let d = suite()
        d.set("galaxy", forKey: ThemeStore.prefKey)
        d.set(true, forKey: ThemeStore.followKey)
        d.set("vi", forKey: Prefs.language)
        d.set("compact", forKey: Density.key)
        d.set("0", forKey: ThemeStore.starsKey)
        d.set("off", forKey: ThemeStore.motionKey)
        d.set(18, forKey: Prefs.terminalFontSize)
        d.set(false, forKey: Prefs.codeWrap)
        d.set("codex", forKey: Prefs.launchAgent)
        d.set(false, forKey: Prefs.notifications)
        d.set(false, forKey: SettingsPrefs.clashToast)
        d.set("0", forKey: "ccm.minimap")
        d.set("auto", forKey: "ccm.workspace.restoreMode")
        d.set("30", forKey: "ccm.shellDoneSeconds")
        d.set("23:30", forKey: "ccm.quiet.from")
        d.set(TipsBridge.withOff(nil, off: true), forKey: TipsBridge.storeKey)
        return d
    }

    func testExportThenImportGivesTheSameValues() throws {
        let exported = try values(changed())
        XCTAssertEqual(exported["ccm.theme"], "galaxy")
        XCTAssertEqual(exported["ccm.termFontSize"], "18")
        XCTAssertEqual(exported["ccm.notify"], "0")
        XCTAssertEqual(exported["ccm.tips.enabled"], "0")
        let target = suite()
        XCTAssertGreaterThan(PagePrefs.apply(exported, to: target), 40)
        XCTAssertEqual(try values(target), exported)
        XCTAssertEqual(target.object(forKey: Prefs.notifications) as? Bool, false)
        XCTAssertEqual(target.integer(forKey: Prefs.terminalFontSize), 18)
        XCTAssertTrue(TipsBridge.isOff(target.string(forKey: TipsBridge.storeKey)))
    }

    func testImportingTheSafetyCopyPutsTheOldSetupBack() throws {
        let d = suite()
        d.set("vi", forKey: Prefs.language)
        let before = try values(d)
        PagePrefs.apply(try values(changed()), to: d)
        XCTAssertEqual(d.string(forKey: ThemeStore.prefKey), "galaxy")
        PagePrefs.apply(before, to: d)
        XCTAssertEqual(try values(d), before)
        XCTAssertNil(d.object(forKey: ThemeStore.prefKey))
    }

    func testOnlyListedPreferencesLeaveTheMac() throws {
        let d = suite()
        let hidden = [
            "ccm.secretGuard": "0", "ccm.apiToken": "ghp_abcdefghijklmnopqrstuvwxyz012345", "ccm.notify.projects": "{\"/Users/demo/x\":\"all\"}",
            "ccm.mac.launch.recent.v1": "/Users/demo/secret", "ccm.mac.diffComments.v1./Users/demo/x": "note", "ccm.mac.prompts.v1": "prompt",
        ]
        for (k, v) in hidden { d.set(v, forKey: k) }
        let exported = try values(d)
        XCTAssertTrue(Set(exported.keys).isDisjoint(with: hidden.keys))
        XCTAssertFalse(exported.values.contains { $0.contains("ghp_") || $0.contains("/Users/") })
    }

    func testWrongTypesAndOutOfRangeValuesKeepTheOldOnes() throws {
        let d = changed()
        let before = try values(d)
        let junk = [
            "ccm.theme": "no-such-theme", "ccm.locale": "xx", "ccm.density": "huge", "ccm.termFontSize": "99", "ccm.codeWrap": "yes",
            "ccm.minimap": "true", "ccm.shellDoneSeconds": "7", "ccm.quiet.from": "25:00", "ccm.defaultAgent": "rm -rf",
            "ccm.next.custom": "[1]", "ccm.font.ui": "comic", "ccm.tips.enabled": "2", "ccm.unknown": "1", "ccm.secretGuard": "0",
        ]
        XCTAssertEqual(PagePrefs.apply(junk, to: d), 0)
        XCTAssertEqual(try values(d), before)
        XCTAssertNil(d.object(forKey: "ccm.unknown"))
        XCTAssertNil(d.object(forKey: "ccm.secretGuard"))
        XCTAssertEqual(PagePrefs.apply([PagePrefs.windowsKey: "not json"], to: d), 0)
        XCTAssertEqual(PagePrefs.apply(["ccm.locale": String(repeating: "x", count: 10_000)], to: d), 0)
    }

    func testWindowsBackupOnlyBringsWhatTheMacUses() throws {
        let windows = """
        {"theme":"galaxy","locale":"vi","term_font":16,"code_wrap":true,"notifications":false,"clash_toast":"no","context_warn":123,
         "default_agent":"codex","ui_font":null,"pinned":["/Users/demo/a"],"group_weights":[1.0],"notes":{"k":"v"},
         "ccm":{"ccm.minimap":"0","ccm.tips.enabled":"0","ccm.unknown":"1","ccm.shellDoneSeconds":"3"}}
        """
        let d = suite()
        XCTAssertEqual(PagePrefs.apply([PagePrefs.windowsKey: windows], to: d), 8)
        let got = try values(d)
        XCTAssertEqual(got["ccm.theme"], "galaxy")
        XCTAssertEqual(got["ccm.locale"], "vi")
        XCTAssertEqual(got["ccm.termFontSize"], "16")
        XCTAssertEqual(got["ccm.notify"], "0")
        XCTAssertEqual(got["ccm.notify.clash"], "1")
        XCTAssertEqual(got["ccm.defaultAgent"], "codex")
        XCTAssertEqual(got["ccm.minimap"], "0")
        XCTAssertEqual(got["ccm.tips.enabled"], "0")
        XCTAssertNil(d.object(forKey: "ccm.contextWarn"))
    }

    @MainActor
    func testRestoreAppliesLocalValuesAndReportsTheCount() async {
        let r = await SetupRig(["ccm:backup-pick": RecoveryFixtures.preview, "ccm:backup-apply": .object([
            "ok": .bool(true), "local": .object(["ccm.minimap": .string("0"), "ccm.unknown": .string("1"), "ccm.theme": .number(3)]),
        ])], page: .about)
        isolate(r)
        await r.model.restore.pick()
        await r.model.restore.apply()
        XCTAssertEqual(r.model.restore.done?.settings, 1)
        XCTAssertFalse(r.model.prefs.flag("minimap"))
    }

    @MainActor
    func testDeclinedImportWritesNothing() async {
        let r = await SetupRig(["ccm:backup-pick": RecoveryFixtures.preview, "ccm:backup-apply": RecoveryFixtures.failed("cancelled")], page: .about)
        isolate(r)
        await r.model.restore.pick()
        await r.model.restore.apply()
        XCTAssertTrue(r.model.prefs.flag("minimap"))
        XCTAssertNil(r.model.restore.done)
    }
}
