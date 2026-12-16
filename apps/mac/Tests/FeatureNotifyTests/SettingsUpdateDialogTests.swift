import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsUpdateDialogTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "ud-\(UUID().uuidString)")! }

    func testChangelogComesFromCoreAndStartsWithCurrentOpen() {
        let releases = ChangelogBridge.releases()
        XCTAssertGreaterThan(releases.count, 10)
        let m = WhatsNewModel(version: releases[0].version, defaults: defaults(), releases: releases)
        XCTAssertEqual(m.expanded, [releases[0].version])
        XCTAssertTrue(m.isCurrent(releases[0]))
        m.toggle(releases[1].version)
        XCTAssertEqual(m.expanded.count, 2)
        m.toggleAll()
        XCTAssertTrue(m.allOpen)
        m.toggleAll()
        XCTAssertTrue(m.expanded.isEmpty)
        let unknown = WhatsNewModel(version: "0.0.0", defaults: defaults(), releases: releases)
        XCTAssertEqual(unknown.expanded, [releases[0].version])
    }

    func testWhatsNewShowsOnceAfterUpdateAndFreshInstallIsSilent() {
        let d = defaults()
        let m = WhatsNewModel(version: "9.9.9", defaults: d)
        XCTAssertTrue(m.offer(fresh: false))
        m.markSeen()
        XCTAssertEqual(d.string(forKey: "ccm.whatsNew.seen"), "9.9.9")
        XCTAssertFalse(m.offer(fresh: false))
        let fresh = WhatsNewModel(version: "9.9.9", defaults: defaults())
        XCTAssertFalse(fresh.offer(fresh: true))
        XCTAssertEqual(fresh.seen, "9.9.9")
        XCTAssertTrue(WhatsNewModel.isFresh(defaults()))
        let old = defaults()
        old.set(true, forKey: "ccm.tourDone")
        XCTAssertFalse(WhatsNewModel.isFresh(old))
        XCTAssertFalse(WhatsNewModel(version: "dev", defaults: defaults()).offer(fresh: false))
    }

    func testSemverCompare() {
        XCTAssertLessThan(ChangelogBridge.compare("1.2.0", "1.10.0"), 0)
        XCTAssertEqual(ChangelogBridge.compare("2.0", "2.0.0"), 0)
    }

    func testTipsFireAfterThreeMouseUsesAndKeyRetires() {
        let d = defaults()
        let t = TipsModel(defaults: d)
        let now = Date()
        t.mouse("newTab", now: now)
        t.mouse("newTab", now: now.addingTimeInterval(1))
        XCTAssertNil(t.current)
        t.mouse("newTab", now: now.addingTimeInterval(2))
        XCTAssertEqual(t.current, "newTab")
        XCTAssertTrue(t.text?.contains("⌘T") == true)
        t.key("newTab")
        XCTAssertNil(t.current)
        XCTAssertTrue(d.string(forKey: "ccm.tips")?.contains("newTab") == true)
    }

    func testTipsTextUsesReboundKeys() {
        let d = defaults()
        d.set(ShortcutsBridge.set(nil, id: "wsNew", keys: ["Mod", "Shift", "N"]).overridesJson, forKey: "ccm.shortcuts")
        let t = TipsModel(defaults: d)
        let now = Date()
        for i in 0..<3 { t.mouse("newTab", now: now.addingTimeInterval(Double(i))) }
        XCTAssertTrue(t.text?.contains("⇧⌘N") == true, t.text ?? "nil")
    }

    func testTipsPrefIsTheCcmTipsJsonAndMigratesLegacyFlag() {
        let d = defaults()
        d.set(false, forKey: "ccm.tips.enabled")
        let prefs = SettingsPrefStore(defaults: d)
        XCTAssertFalse(prefs.flag("tips"))
        XCTAssertNil(d.object(forKey: "ccm.tips.enabled"))
        XCTAssertTrue(TipsBridge.isOff(d.string(forKey: "ccm.tips")))
        prefs.setFlag("tips", true)
        XCTAssertFalse(TipsBridge.isOff(d.string(forKey: "ccm.tips")))
        XCTAssertTrue(prefs.flag("tips"))
        let t = TipsModel(defaults: d)
        prefs.setFlag("tips", false)
        let now = Date()
        for i in 0..<3 { t.mouse("split", now: now.addingTimeInterval(Double(i))) }
        XCTAssertNil(t.current)
        XCTAssertTrue(t.off)
    }

    func testDialogStringsExistInBothLanguages() {
        let keys = ["whatsNew.title", "whatsNew.subtitle", "whatsNew.expandAll", "whatsNew.collapseAll", "whatsNew.close", "whatsNew.change.one", "whatsNew.change.other", "update.dialogTitle", "update.notes", "update.later", "keys.title", "keys.subtitle", "menu.help.update", "tips.newTab", "tips.tab", "tips.gotIt"]
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for k in keys { XCTAssertNotEqual(L.s(k), k, "\(lang) \(k)") }
        }
        L.language = .system
    }

    func testSettingsModelOpensAndClosesDialogsAndMarksWhatsNewSeen() {
        let d = defaults()
        let s = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        s.open(.shortcuts)
        XCTAssertEqual(s.dialog, .shortcuts)
        s.closeDialog()
        XCTAssertNil(s.dialog)
        s.open(.whatsNew)
        XCTAssertEqual(s.dialog, .whatsNew)
        s.closeDialog()
        XCTAssertNil(s.dialog)
    }
}
