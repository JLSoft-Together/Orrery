import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
final class ElevationChromeTests: XCTestCase {
    private func store(_ id: ThemeId) -> ThemeStore {
        ThemeStore(defaults: UserDefaults(suiteName: "chrome-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
    }

    func testEveryVariantHasChromeAndPane() {
        for id in ThemeId.allCases {
            let c = ElevationChrome.resolve(id, custom: nil, random: nil)
            XCTAssertGreaterThan(c.hairline.a, 0, id.rawValue)
            XCTAssertGreaterThan(c.shadowFloating.a, c.shadowRaised.a, id.rawValue)
            let p = PaneChrome.resolve(id)
            XCTAssertGreaterThan(p.headHeight, 0, id.rawValue)
            XCTAssertEqual(p.tabRadius, p.tabHeight / 2, id.rawValue)
        }
    }

    func testThreeLevelsOnly() {
        let c = ElevationChrome.frame
        XCTAssertNil(c.shadow(.flat))
        XCTAssertNil(c.shadow(.hairline))
        XCTAssertEqual(c.shadow(.raised)?.dy, 1)
        XCTAssertEqual(c.shadow(.raised)?.blur, 2)
        XCTAssertEqual(c.shadow(.floating)?.dy, 12)
        XCTAssertEqual(c.shadow(.floating)?.blur, 32)
        XCTAssertEqual(c.shadow(.floating)?.spread, -8)
        XCTAssertNil(c.ring(.raised))
        XCTAssertNil(c.ring(.flat))
        XCTAssertEqual(c.ring(.hairline)?.width, 1)
        XCTAssertEqual(c.ring(.floating)?.color, c.hairline)
    }

    func testStoreFollowsThemeChange() {
        let s = store(.orreryDark)
        let dark = s.chrome
        XCTAssertEqual(dark, ElevationChrome.resolve(.orreryDark, custom: nil, random: nil))
        s.id = .orreryLight
        XCTAssertEqual(s.chrome, ElevationChrome.resolve(.orreryLight, custom: nil, random: nil))
        XCTAssertNotEqual(s.chrome, dark)
        XCTAssertEqual(s.pane, PaneChrome.resolve(.orreryLight))
    }

    func testPaneMatchesShape() {
        for id in ThemeId.allCases {
            let shape = ThemeCatalog.shape(for: id)
            let pane = PaneChrome.resolve(id)
            XCTAssertEqual(pane.headHeight, shape.paneHead, id.rawValue)
            XCTAssertEqual(pane.tabHeight, shape.tab, id.rawValue)
        }
    }

    func testPaneColorsComeFromChrome() {
        let c = ElevationChrome.frame
        let colors = PaneColors(c)
        XCTAssertEqual(colors.border, c.hairline)
        XCTAssertEqual(colors.tabHover, c.tintHover)
        XCTAssertEqual(colors.tabActive, c.tintSelected)
        XCTAssertEqual(colors.tabActiveAccent, c.tintAccent)
    }
}
