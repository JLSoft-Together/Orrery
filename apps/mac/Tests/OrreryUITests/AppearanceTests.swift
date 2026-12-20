import AppKit
import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
final class AppearanceTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    override func tearDown() async throws {
        Fonts.selection = FontSelection()
    }

    private func defaults() -> UserDefaults { UserDefaults(suiteName: "appearance-\(UUID().uuidString)")! }

    func testZoomMathMatchesShellAppearance() {
        XCTAssertEqual(UIZoom.next(0, .zoomIn), 0.5)
        XCTAssertEqual(UIZoom.next(3, .zoomIn), 3)
        XCTAssertEqual(UIZoom.next(-3, .zoomOut), -3)
        XCTAssertEqual(UIZoom.next(2, .reset), 0)
        XCTAssertEqual(UIZoom.clamp(0.74), 0.5)
        XCTAssertEqual(UIZoom.clamp(.nan), 0)
        XCTAssertEqual(UIZoom.percent(0), 100)
        XCTAssertEqual(UIZoom.percent(1), 120)
        XCTAssertEqual(UIZoom.percent(-0.5), 91)
        XCTAssertEqual(UIZoom.percent(3), 173)
        XCTAssertEqual(UIZoom.prefKey, "ccm.zoom")
    }

    func testZoomPersistsAndScalesType() {
        let d = defaults()
        let s = ThemeStore(defaults: d, override: "orrery-dark")
        XCTAssertEqual(s.zoomPercent, 100)
        let rev = s.typeRevision
        XCTAssertEqual(s.applyZoom(.zoomIn), 110)
        XCTAssertEqual(d.double(forKey: "ccm.zoom"), 0.5)
        XCTAssertEqual(s.typeRevision, rev + 1)
        XCTAssertEqual(TypeStyle.body.nsFont.pointSize, 13 * CGFloat(UIZoom.factor(0.5)), accuracy: 0.01)
        XCTAssertEqual(TypeStyle.mono.nsFont.pointSize, 12, accuracy: 0.01)
        s.applyZoom(.zoomIn)
        s.applyZoom(.zoomIn)
        XCTAssertEqual(ThemeStore(defaults: d, override: "orrery-dark").zoom, 1.5)
        XCTAssertEqual(s.applyZoom(.reset), 100)
        XCTAssertEqual(TypeStyle.body.nsFont.pointSize, 13, accuracy: 0.01)
    }

    func testZoomClampsSavedValue() {
        let d = defaults()
        d.set(9.0, forKey: "ccm.zoom")
        XCTAssertEqual(ThemeStore(defaults: d).zoom, 3)
        d.set(-8.0, forKey: "ccm.zoom")
        XCTAssertEqual(ThemeStore(defaults: d).zoom, -3)
    }

    func testFontPrefsUseWebKeysAndRejectUnknownIds() {
        let d = defaults()
        let s = ThemeStore(defaults: d)
        XCTAssertEqual(s.uiFontId, "geist")
        XCTAssertEqual(s.codeFontId, "geist-mono")
        s.uiFontId = "inter"
        s.codeFontId = "fira-code"
        XCTAssertEqual(d.string(forKey: "ccm.font.ui"), "inter")
        XCTAssertEqual(d.string(forKey: "ccm.font.code"), "fira-code")
        let again = ThemeStore(defaults: d)
        XCTAssertEqual(again.uiFontId, "inter")
        XCTAssertEqual(again.codeFontId, "fira-code")
        d.set("nope", forKey: "ccm.font.ui")
        d.set("inter", forKey: "ccm.font.code")
        let bad = ThemeStore(defaults: d)
        XCTAssertEqual(bad.uiFontId, "geist")
        XCTAssertEqual(bad.codeFontId, "geist-mono")
    }

    func testSavedSystemFontIsKept() {
        let d = defaults()
        d.set("system", forKey: "ccm.font.ui")
        d.set("menlo", forKey: "ccm.font.code")
        let s = ThemeStore(defaults: d)
        XCTAssertEqual(s.uiFontId, "system")
        XCTAssertEqual(s.codeFontId, "menlo")
    }

    func testGeistIsBundledForBothKinds() {
        XCTAssertTrue(Fonts.isValid(.ui, FontSelection.defaultUiId))
        XCTAssertTrue(Fonts.isValid(.code, FontSelection.defaultCodeId))
        XCTAssertNotNil(FontRegistry.font(id: "geist", size: 13))
        XCTAssertNotNil(FontRegistry.font(id: "geist-mono", size: 13))
    }

    func testChoicesMirrorWebCatalog() {
        let ui = Fonts.choices(.ui).map(\.id)
        let code = Fonts.choices(.code).map(\.id)
        XCTAssertEqual(ui.first, "system")
        XCTAssertEqual(ui.count, 1 + 10)
        XCTAssertEqual(code.first, "system")
        XCTAssertTrue(code.contains("menlo"))
        XCTAssertTrue(code.contains("courier-new"))
        XCTAssertFalse(code.contains("consolas"))
        XCTAssertEqual(code.count, 1 + 2 + 10)
    }

    func testPickedFontsReachTypeStyle() {
        let s = ThemeStore(defaults: defaults())
        s.uiFontId = "inter"
        XCTAssertEqual(TypeStyle.body.nsFont.familyName, "Inter")
        s.codeFontId = "fira-code"
        XCTAssertEqual(TypeStyle.mono.nsFont.familyName, "Fira Code")
        s.codeFontId = "menlo"
        XCTAssertEqual(TypeStyle.mono.nsFont.familyName, "Menlo")
        s.uiFontId = "system"
        s.codeFontId = "system"
        XCTAssertEqual(TypeStyle.mono.nsFont.familyName, FontRegistry.codeFont(size: 12).familyName)
        XCTAssertEqual(TypeStyle.body.nsFont, NSFont.systemFont(ofSize: 13))
    }

    func testThemeSwitchUnder100msForEveryVariant() {
        let s = ThemeStore(defaults: defaults(), override: "orrery-dark")
        for id in ThemeId.allCases { _ = id.tokens }
        for id in ThemeId.allCases {
            let start = DispatchTime.now().uptimeNanoseconds
            s.id = id
            let ms = Double(DispatchTime.now().uptimeNanoseconds - start) / 1_000_000
            XCTAssertLessThan(ms, 100, id.rawValue)
        }
    }

    func testMotionPrefUsesWebKey() {
        let d = defaults()
        let s = ThemeStore(defaults: d, osReducedMotion: false)
        XCTAssertEqual(s.motion, .full)
        s.motionPref = .off
        XCTAssertEqual(d.string(forKey: "ccm.next.motion"), "off")
        XCTAssertEqual(ThemeStore(defaults: d, osReducedMotion: false).motion, .off)
        s.motionPref = .reduced
        XCTAssertEqual(s.motion, .reduced)
    }

    func testZoomCommandsHaveShortcutsAndStrings() {
        for c in [CommandId.zoomIn, .zoomOut, .zoomReset] {
            XCTAssertNotNil(c.shortcut)
            XCTAssertNotEqual(L.s(c.titleKey), c.titleKey)
        }
        for k in ["settings.uiFont", "settings.codeFont", "settings.motion", "settings.zoom", "settings.fonts", "motion.full", "motion.reduced", "motion.off", "font.system"] {
            for lang in [AppLanguage.en, .vi] {
                let saved = L.language
                L.language = lang
                XCTAssertNotEqual(L.s(k), k, "\(k) \(lang)")
                L.language = saved
            }
        }
    }
}
