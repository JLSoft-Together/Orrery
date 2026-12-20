import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsAppearanceTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "ap-\(UUID().uuidString)")! }

    private func store(_ d: UserDefaults, _ key: String = "orrery-dark") -> ThemeStore {
        ThemeStore(defaults: d, override: key, osReducedMotion: false)
    }

    func testCardsAreEightPlusFifteenLegacyEqualsTwentyThree() {
        XCTAssertEqual(ThemePicker.mainCards.map(\.theme), ["neutral", "mist", "graphite", "mono", "galaxy", "orrery", "random", "custom"])
        XCTAssertEqual(ThemePicker.legacyCards.count, 15)
        XCTAssertEqual(ThemePicker.cards.count, 23)
        XCTAssertTrue(ThemePicker.cards.first { $0.theme == "galaxy" }?.stars == true)
        XCTAssertEqual(ThemePicker.cards.first { $0.theme == "mist" }?.keys, ["mist-light", "mist-dark"])
    }

    func testPickKeepsSchemeAndFallsBackForDarkOnly() {
        let t = store(defaults(), "mist-light")
        t.pick(ThemePicker.cards.first { $0.theme == "graphite" }!)
        XCTAssertEqual(t.id.rawValue, "graphite-light")
        t.pick(ThemePicker.cards.first { $0.theme == "galaxy" }!)
        XCTAssertEqual(t.id.rawValue, "galaxy")
        t.pick(ThemePicker.cards.first { $0.theme == "orrery" }!)
        XCTAssertEqual(t.id.rawValue, "orrery-dark")
    }

    func testModeSwitchAndAvailability() {
        let t = store(defaults(), "orrery-dark")
        t.setMode(.light)
        XCTAssertEqual(t.id.rawValue, "orrery-light")
        XCTAssertEqual(t.mode, .light)
        XCTAssertFalse(ThemePicker.modeAvailable(.light, current: ThemeId(rawValue: "galaxy")!))
        XCTAssertTrue(ThemePicker.modeAvailable(.light, current: ThemeId(rawValue: "monokai")!) == false)
        XCTAssertEqual(ThemePicker.pairKey("xcode-dark", dark: false), "xcode-light")
        XCTAssertEqual(ThemePicker.pairKey("dark", dark: false), "light")
        XCTAssertEqual(ThemePicker.pairKey("light", dark: true), "dark")
    }

    func testFollowSystemPersistsAndAdoptsSystemScheme() {
        let d = defaults()
        let t = store(d, "mist-light")
        t.setMode(.system)
        XCTAssertTrue(t.followSystem)
        XCTAssertEqual(t.mode, .system)
        XCTAssertEqual(t.id.variant.isDark, ThemePicker.systemIsDark())
        XCTAssertTrue(d.bool(forKey: ThemeStore.followKey))
        let again = ThemeStore(defaults: d, osReducedMotion: false)
        XCTAssertTrue(again.followSystem)
    }

    func testStarsPrefGatesStarsOnAndPersists() {
        let d = defaults()
        let t = store(d, "galaxy")
        XCTAssertTrue(t.starsOn)
        t.starsPref = false
        XCTAssertFalse(t.starsOn)
        XCTAssertEqual(d.string(forKey: ThemeStore.starsKey), "0")
        XCTAssertFalse(ThemeStore(defaults: d, override: "galaxy", osReducedMotion: false).starsOn)
    }

    func testCustomBuilderEditsResetSeedAndRecent() {
        let d = defaults()
        let t = store(d, "mist-dark")
        t.pick(ThemePicker.cards.first { $0.theme == "custom" }!)
        XCTAssertEqual(t.id.variant.theme, "custom")
        XCTAssertNotNil(t.customJson)
        let before = t.tokens.accent
        t.editCustom(accent: "#cc3366")
        XCTAssertEqual(t.custom.accent, "#cc3366")
        XCTAssertNotEqual(t.tokens.accent, before)
        t.editCustom(glowA: "#112233", glowB: "#445566", autoGlow: false)
        XCTAssertFalse(t.custom.autoGlow)
        XCTAssertEqual(t.custom.glowA, "#112233")
        t.commitCustom("#cc3366")
        XCTAssertEqual(t.custom.recent.first, "#cc3366")
        t.resetCustom(seed: "graphite")
        XCTAssertEqual(t.custom.seed, "graphite")
        XCTAssertEqual(t.custom.recent.first, "#cc3366")
        XCTAssertNotNil(d.string(forKey: ThemeStore.customKey))
    }

    func testCustomTextStaysReadableAndFlagsAdjustment() {
        let t = store(defaults(), "mist-dark")
        t.pick(ThemePicker.cards.first { $0.theme == "custom" }!)
        t.editCustom(accent: "#fff200")
        let ink = RGBA(rgba8: t.tokens.ink), canvas = RGBA(rgba8: t.tokens.canvas)
        XCTAssertGreaterThanOrEqual(RGBA.contrast(ink, canvas), 4.5)
    }

    func testRandomPaletteReshuffleHoldPickDrop() {
        let d = defaults()
        let t = store(d, "mist-dark")
        t.pick(ThemePicker.cards.first { $0.theme == "random" }!)
        XCTAssertNotNil(t.randomJson)
        let s0 = t.random.seed
        t.reshuffleRandom()
        XCTAssertNotEqual(t.random.seed, s0)
        XCTAssertFalse(t.random.held)
        t.holdRandom()
        XCTAssertTrue(t.random.held)
        let kept = t.random.seed
        XCTAssertEqual(t.random.pins.map(\.seed), [kept])
        t.reshuffleRandom()
        t.pickRandom(kept)
        XCTAssertEqual(t.random.seed, kept)
        t.dropRandom(kept)
        XCTAssertTrue(t.random.pins.isEmpty)
        XCTAssertNotNil(d.string(forKey: ThemeStore.randomKey))
    }

    func testRandomThemeRerollsAtLaunchUnlessHeld() {
        let d = defaults()
        let t = store(d, "mist-dark")
        t.pick(ThemePicker.cards.first { $0.theme == "random" }!)
        let seed = t.random.seed
        let next = ThemeStore(defaults: d, osReducedMotion: false)
        XCTAssertEqual(next.id.variant.theme, "random")
        XCTAssertNotEqual(next.random.seed, seed)
        next.holdRandom()
        let held = next.random.seed
        XCTAssertEqual(ThemeStore(defaults: d, osReducedMotion: false).random.seed, held)
    }

    func testAppearancePrefsPersistAndFooterKeyIsBool() {
        let d = defaults()
        let p = AppearancePrefs(defaults: d)
        XCTAssertEqual(p.density, "regular")
        XCTAssertTrue(p.footerSys)
        p.density = "comfy"
        p.footerSys = false
        p.clearTerm = true
        p.starsPanels = false
        p.density = "bogus"
        let q = AppearancePrefs(defaults: d)
        XCTAssertEqual(q.density, "comfy")
        XCTAssertFalse(q.footerSys)
        XCTAssertEqual(d.object(forKey: "ccm.footerSys") as? Bool, false)
        XCTAssertTrue(q.clearTerm)
        XCTAssertFalse(q.starsPanels)
    }

    func testAppearancePrefsPushLookToThemeStore() {
        let d = defaults()
        let t = store(d, "galaxy")
        let m = SettingsModel(theme: t, defaults: d)
        m.appearance.density = "compact"
        m.appearance.clearTerm = true
        m.appearance.starsPanels = false
        XCTAssertEqual(t.density, .compact)
        XCTAssertTrue(t.clearTerm)
        XCTAssertFalse(t.starsPanels)
        m.appearance.density = "bogus"
        XCTAssertEqual(t.density, .compact)
    }

    func testAppearanceRowsAreSearchable() {
        let ids = Set(SettingsRegistry.index.map(\.id))
        for id in ["mode", "customTheme", "randomPalette", "clearTerm", "density", "stars", "starsPanels", "footerSys"] { XCTAssertTrue(ids.contains(id), id) }
        for e in SettingsRegistry.index where e.page == .appearance { XCTAssertNotEqual(L.s(e.labelKey), e.labelKey, e.labelKey) }
    }

    func testAppearanceStringsExistInBothLanguages() {
        let keys = ["mist.settings.palette", "mist.settings.mode", "mist.custom.title", "mist.custom.accent", "mist.random.reshuffle", "mist.random.keep", "themeV96.viewAll", "themeV96.moreCount", "themeV96.density.comfy", "themeColor.change", "set.footerSys", "mist.palette.desc.mist"]
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for k in keys { XCTAssertNotEqual(L.s(k), k, "\(lang) \(k)") }
        }
        L.language = .system
    }
}
