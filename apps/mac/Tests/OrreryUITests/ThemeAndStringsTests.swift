import XCTest
import OrreryBridge
@testable import OrreryUI

final class ThemeAndStringsTests: XCTestCase {
    func testTextContrast() {
        for id in ThemeId.core {
            let p = id.palette
            for bg in [p.surface, p.chrome, p.canvas] {
                XCTAssertGreaterThanOrEqual(RGBA.contrast(p.ink, bg), 4.5, "\(id) ink")
                XCTAssertGreaterThanOrEqual(RGBA.contrast(p.ink2, bg), 4.5, "\(id) ink2")
                XCTAssertGreaterThanOrEqual(RGBA.contrast(p.ink3, bg), 3.0, "\(id) ink3")
            }
            for status in SessionStatus.allCases {
                XCTAssertGreaterThanOrEqual(RGBA.contrast(status.tint(p), p.surface), 3.0, "\(id) \(status)")
            }
            let t = p.terminal
            XCTAssertGreaterThanOrEqual(RGBA.contrast(t.foreground, t.background), 4.5, "\(id) terminal")
            XCTAssertEqual(t.ansi.count, 16)
            for i in [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14] {
                XCTAssertGreaterThanOrEqual(RGBA.contrast(t.ansi[i], t.background), 3.0, "\(id) ansi \(i)")
            }
            XCTAssertGreaterThanOrEqual(RGBA.contrast(t.ansi[0], t.background), p.isDark ? 1 : 4.5, "\(id) ansi black")
        }
    }

    func testTerminalFollowsThemeLightness() {
        for id in ThemeId.core {
            let p = id.palette
            XCTAssertEqual(p.terminal.background.luminance > 0.5, !p.isDark, "\(id)")
            XCTAssertEqual(p.well, p.terminal.background)
        }
    }

    func testGalaxyIsPureBlack() {
        let p = ThemeId.galaxy.palette
        for c in [p.canvas, p.chrome, p.surface, p.sunken, p.terminal.background] {
            XCTAssertEqual(c, RGBA(0x000000))
        }
        for c in [p.ink, p.ink2] { XCTAssertGreaterThanOrEqual(RGBA.contrast(c, p.raised), 4.5) }
    }

    func testEveryStatusHasSymbolAndLabel() {
        for status in SessionStatus.allCases {
            XCTAssertFalse(status.symbol.isEmpty)
            XCTAssertNotEqual(L.s(status.labelKey), status.labelKey)
        }
        for id in ThemeId.core {
            XCTAssertNotEqual(L.s(id.labelKey), id.labelKey)
        }
    }

    func testCatalogHasEnglishAndVietnameseForEveryKey() throws {
        let bundle = L.bundle
        let langs = Set(bundle.localizations)
        XCTAssertTrue(langs.contains("en"), "\(langs)")
        XCTAssertTrue(langs.contains("vi"), "\(langs)")
        let en = try table(bundle, "en")
        let vi = try table(bundle, "vi")
        XCTAssertFalse(en.isEmpty)
        XCTAssertEqual(Set(en.keys), Set(vi.keys))
        for (k, v) in vi {
            XCTAssertFalse(v.isEmpty, k)
            XCTAssertFalse(v.contains("—") || v.contains("·"), k)
        }
    }

    @MainActor
    func testThemeStorePersists() {
        let d = UserDefaults(suiteName: "theme-\(UUID().uuidString)")!
        let s = ThemeStore(defaults: d)
        do {
            let start = ThemeId.neutral(dark: ThemePicker.systemIsDark())
            XCTAssertEqual(s.id, start)
            s.cycle()
            let all = ThemeId.allCases
            let next = all[(all.firstIndex(of: start)! + 1) % all.count]
            XCTAssertEqual(ThemeStore(defaults: d).id, next)
        }
    }

    func testBundledCodeFontLoads() {
        let f = FontRegistry.codeFont(size: 13)
        XCTAssertTrue(FontRegistry.isBundledCodeFontReady)
        XCTAssertEqual(f.familyName, FontRegistry.codeFamily)
    }

    private func table(_ bundle: Bundle, _ lang: String) throws -> [String: String] {
        let dir = try XCTUnwrap(bundle.path(forResource: lang, ofType: "lproj"))
        let url = URL(fileURLWithPath: dir).appendingPathComponent("Localizable.strings")
        let data = try Data(contentsOf: url)
        let plist = try PropertyListSerialization.propertyList(from: data, format: nil)
        return try XCTUnwrap(plist as? [String: String])
    }
}
