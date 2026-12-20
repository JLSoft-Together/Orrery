import XCTest
import SwiftUI
@testable import OrreryUI

@MainActor
final class ThemeLookTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "look-\(UUID().uuidString)")! }

    private func store(_ d: UserDefaults, _ key: String) -> ThemeStore {
        ThemeStore(defaults: d, override: key, osReducedMotion: true)
    }

    func testDensityRowsFollowLegacyRatios() {
        XCTAssertEqual(Density.compact.row(42), 35)
        XCTAssertEqual(Density.regular.row(42), 42)
        XCTAssertEqual(Density.comfy.row(42), 49)
        XCTAssertEqual([Density.compact, .regular, .comfy].map(\.paneHead), [30, 34, 38])
        XCTAssertEqual([Density.compact, .regular, .comfy].map(\.settingsPadY), [6, 9, 12])
        XCTAssertEqual(Density(stored: "bogus"), .regular)
        XCTAssertEqual(Density(stored: nil), .regular)
        XCTAssertEqual(Density(stored: "comfy"), .comfy)
    }

    func testStoreLoadsLookFromDefaultsAndAppliesChanges() {
        let d = defaults()
        d.set("compact", forKey: "ccm.density")
        d.set("1", forKey: "ccm.next.clearTerm")
        d.set("0", forKey: "ccm.starsPanels")
        let t = store(d, "orrery-dark")
        XCTAssertEqual(t.density, .compact)
        XCTAssertTrue(t.clearTerm)
        XCTAssertFalse(t.starsPanels)
        t.applyLook(density: "comfy", clearTerm: false, starsPanels: true)
        XCTAssertEqual(t.density, .comfy)
        XCTAssertFalse(t.clearTerm)
        XCTAssertTrue(t.starsPanels)
    }

    func testDefaultsKeepPanelsSolid() {
        let galaxy = store(defaults(), "galaxy")
        XCTAssertFalse(galaxy.starsPanels)
        XCTAssertFalse(galaxy.clearTerm)
        XCTAssertFalse(galaxy.panelsClear)
        let d = defaults()
        d.set("1", forKey: "ccm.starsPanels")
        XCTAssertTrue(store(d, "galaxy").starsPanels)
        let e = defaults()
        e.set("0", forKey: "ccm.starsPanels")
        XCTAssertFalse(store(e, "galaxy").starsPanels)
    }

    func testStarsPanelsMakePanelsAndWellClearOnlyWhenStarsShow() {
        let galaxy = store(defaults(), "galaxy")
        galaxy.applyLook(density: "regular", clearTerm: false, starsPanels: true)
        XCTAssertTrue(galaxy.starsOn)
        XCTAssertTrue(galaxy.panelsClear)
        XCTAssertEqual(galaxy.surfaceColor(.surface).a, 0)
        XCTAssertEqual(galaxy.surfaceColor(.well).a, 0)
        XCTAssertEqual(galaxy.surfaceColor(.canvas), galaxy.palette.canvas)
        XCTAssertEqual(galaxy.terminalPalette.terminal.background.a, 0)
        galaxy.applyLook(density: "regular", clearTerm: false, starsPanels: false)
        XCTAssertFalse(galaxy.panelsClear)
        XCTAssertEqual(galaxy.surfaceColor(.surface), galaxy.palette.surface)
        XCTAssertEqual(galaxy.terminalPalette, galaxy.palette)
        galaxy.applyLook(density: "regular", clearTerm: true, starsPanels: false)
        XCTAssertEqual(galaxy.surfaceColor(.well), galaxy.palette.canvas)
        XCTAssertEqual(galaxy.terminalPalette.terminal.background.a, 0)
        let plain = store(defaults(), "orrery-dark")
        plain.applyLook(density: "regular", clearTerm: false, starsPanels: true)
        XCTAssertFalse(plain.panelsClear)
        XCTAssertEqual(plain.surfaceColor(.surface), plain.palette.surface)
    }
}
