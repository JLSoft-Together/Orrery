import XCTest
import OrreryBridge
@testable import OrreryUI

final class ThemeStoreTests: XCTestCase {
    private func hex(_ c: RGBA) -> UInt32 {
        (UInt32((c.r * 255).rounded()) << 16) | (UInt32((c.g * 255).rounded()) << 8) | UInt32((c.b * 255).rounded())
    }

    func testEveryVariantInThemesJsonResolves() {
        let all = ThemeId.allCases
        XCTAssertEqual(all.count, 30)
        XCTAssertEqual(Set(all.map(\.rawValue)).count, 30)
        for id in all {
            let t = id.tokens
            XCTAssertNotEqual(t.canvas, 0, id.rawValue)
            XCTAssertNotEqual(t.ink, t.canvas, id.rawValue)
            XCTAssertFalse(id.label.isEmpty)
            XCTAssertEqual(id.palette.isDark, id.variant.isDark, id.rawValue)
        }
        for key in ["mist-light", "mist-dark", "graphite-dark", "mono-light", "orrery-light", "galaxy", "xcode-dark", "dracula", "console", "custom-light", "custom-dark", "random-light", "random-dark"] {
            XCTAssertNotNil(ThemeId(rawValue: key), key)
        }
        XCTAssertNil(ThemeId(rawValue: "nebula"))
        XCTAssertEqual(ThemeId(resolving: "nebula")?.rawValue, "mist-light")
        XCTAssertNil(ThemeId(resolving: "no-such-theme"))
    }

    func testCatalogCoversGeneratedAndLegacyKinds() {
        let kinds = Dictionary(grouping: ThemeCatalog.variants, by: \.kind).mapValues(\.count)
        XCTAssertEqual(kinds["palette"], 9)
        XCTAssertEqual(kinds["legacy"], 15)
        XCTAssertEqual(kinds["generated"], 4)
        XCTAssertTrue(ThemeCatalog.variant("galaxy")?.stars == true)
    }

    func testTokensDecodeToExpectedHex() {
        let t = ThemeId.orreryLight.tokens
        XCTAssertEqual(t.rgba("ink"), RGBA(rgba8: t.ink))
        XCTAssertEqual(t.inkColor, RGBA(rgba8: t.ink).color)
        XCTAssertEqual(RGBA(rgba8: 0xeef3f6ff), RGBA(0xeef3f6))
        XCTAssertEqual(RGBA(rgba8: 0x1c3c501a).a, Double(0x1a) / 255, accuracy: 1e-9)
        XCTAssertNil(t.rgba("bg-image"))
        XCTAssertFalse(t.bgImage.isEmpty)
    }

    @MainActor
    func testStoreChangeUpdatesPaletteAndTokens() {
        let d = UserDefaults(suiteName: "tstore-\(UUID().uuidString)")!
        let s = ThemeStore(defaults: d, override: "orrery-light")
        let light = s.tokens
        XCTAssertEqual(hex(s.palette.ink), hex(RGBA(rgba8: light.ink)))
        XCTAssertFalse(s.palette.isDark)
        s.id = .galaxy
        XCTAssertTrue(s.palette.isDark)
        XCTAssertNotEqual(s.tokens, light)
        XCTAssertEqual(hex(s.palette.ink), hex(RGBA(rgba8: s.tokens.ink)))
        XCTAssertEqual(hex(s.palette.canvas), 0x000000)
        XCTAssertEqual(d.string(forKey: ThemeStore.prefKey), "galaxy")
        for id in ThemeId.allCases {
            s.id = id
            XCTAssertEqual(s.tokens, ThemeCatalog.resolve(id), id.rawValue)
        }
    }

    @MainActor
    func testStoreRestoresSavedAndAliasIds() {
        let d = UserDefaults(suiteName: "tstore-\(UUID().uuidString)")!
        d.set("dracula", forKey: ThemeStore.prefKey)
        XCTAssertEqual(ThemeStore(defaults: d).id.rawValue, "dracula")
        d.set("nebula", forKey: ThemeStore.prefKey)
        XCTAssertEqual(ThemeStore(defaults: d).id.rawValue, "mist-light")
        d.set("garbage", forKey: ThemeStore.prefKey)
        XCTAssertEqual(ThemeStore(defaults: d).id, .neutral(dark: ThemePicker.systemIsDark()))
    }

    @MainActor
    func testUnsavedThemeDefaultsToNeutralAndSavedIsKept() {
        let d = UserDefaults(suiteName: "tstore-\(UUID().uuidString)")!
        XCTAssertNil(d.string(forKey: ThemeStore.prefKey))
        XCTAssertEqual(ThemeStore(defaults: d).id, .neutral(dark: ThemePicker.systemIsDark()))
        XCTAssertNil(d.string(forKey: ThemeStore.prefKey))
        for id in [ThemeId.neutralLight, .neutralDark] {
            XCTAssertNotNil(ThemeId(rawValue: id.rawValue))
            XCTAssertEqual(ThemeStore(defaults: d, override: id.rawValue).id, id)
        }
        d.set("orrery-dark", forKey: ThemeStore.prefKey)
        XCTAssertEqual(ThemeStore(defaults: d).id, .orreryDark)
        d.set("galaxy", forKey: ThemeStore.prefKey)
        XCTAssertEqual(ThemeStore(defaults: d).id, .galaxy)
    }

    func testCoreThemesKeepStrictReadability() {
        for id in ThemeId.core {
            let p = id.palette
            XCTAssertGreaterThanOrEqual(RGBA.contrast(p.ink, p.surface), 4.5, id.rawValue)
            XCTAssertGreaterThanOrEqual(RGBA.contrast(p.terminal.foreground, p.terminal.background), 4.5, id.rawValue)
        }
    }
}
