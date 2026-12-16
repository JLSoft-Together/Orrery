import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
final class ShapeTests: XCTestCase {
    private func store(_ id: String) -> ThemeStore {
        ThemeStore(defaults: UserDefaults(suiteName: "shape-\(UUID().uuidString)")!, override: id, osReducedMotion: true)
    }

    func testFrameThemesKeepFrameShape() {
        for id in ["orrery-light", "orrery-dark", "galaxy"] {
            let s = store(id).shape
            XCTAssertEqual(s, ThemeShape.frame, id)
            XCTAssertNil(s.cardShadow, id)
            XCTAssertTrue(s.usesFrameShadow)
            XCTAssertEqual(s.radiusCard, Radius.card)
            XCTAssertEqual(s.radiusControl, Radius.control)
        }
    }

    func testLegacyThemesCarryOwnShape() {
        let legacy = ThemeCatalog.variants.filter { $0.kind == "legacy" }
        XCTAssertEqual(Set(legacy.map(\.theme)).count, 15)
        for v in legacy {
            let s = ThemeCatalog.shape(for: ThemeId(known: v.key))
            XCTAssertNotNil(s.cardShadow, v.key)
            XCTAssertFalse(s.usesFrameShadow)
            XCTAssertEqual(s.radiusCard, v.theme == "console" ? 6 : 12, v.key)
        }
    }

    func testConsoleShapeAndLabel() {
        let s = store("console").shape
        XCTAssertEqual(s.radiusCard, 6)
        XCTAssertEqual(s.radiusControl, 4)
        XCTAssertEqual(s.radiusInner, 3)
        XCTAssertEqual(s.gapShell, 6)
        XCTAssertEqual(s.paneRingWidth, 1)
        XCTAssertTrue(s.labelMono)
        XCTAssertTrue(s.labelUpper)
        XCTAssertEqual(s.labelTrackingEm, 0.08, accuracy: 1e-9)
        XCTAssertEqual(s.cardShadow, [ShadowLayer(x: 0, y: 0, blur: 0, spread: 1, color: RGBA(0x262a31))])
        let plain = store("dracula").shape
        XCTAssertFalse(plain.labelMono)
        XCTAssertFalse(plain.labelUpper)
        XCTAssertEqual(plain.labelTrackingEm, 0)
    }

    func testShapeFollowsThemeChange() {
        let s = store("orrery-dark")
        XCTAssertEqual(s.shape.radiusCard, 12)
        s.id = ThemeId(known: "console")
        XCTAssertEqual(s.shape.radiusCard, 6)
        s.id = .orreryLight
        XCTAssertEqual(s.shape, ThemeShape.frame)
    }

    func testUnknownKeyFallsBackToFrame() {
        XCTAssertEqual(ThemeShape(ThemeBridge.shape(key: "nope")), ThemeShape.frame)
    }

    func testShadowParsesRingsAndBlurLayers() {
        let l = ShadowCss.parse("0 0 0 0.5px rgb(0 0 0 / 0.07), 0 1px 3px rgb(0 0 0 / 0.05)")
        XCTAssertEqual(l.count, 2)
        XCTAssertTrue(l[0].isRing)
        XCTAssertEqual(l[0].spread, 0.5)
        XCTAssertEqual(l[0].color.a, 0.07, accuracy: 1e-9)
        XCTAssertFalse(l[1].isRing)
        XCTAssertEqual(l[1].y, 1)
        XCTAssertEqual(l[1].blur, 3)
        let hex = ShadowCss.parse("0 0 0 1px #262a31")
        XCTAssertEqual(hex.first?.color, RGBA(0x262a31))
        XCTAssertEqual(ShadowCss.parse("0 2px 4px rgba(255, 0, 0, 50%)").first?.color.a ?? 0, 0.5, accuracy: 1e-9)
        XCTAssertTrue(ShadowCss.parse("inset 0 1px 0 #fff").isEmpty)
        XCTAssertTrue(ShadowCss.parse("none").isEmpty)
        XCTAssertTrue(ShadowCss.parse("").isEmpty)
    }

    func testNoThemeIdBranchesInKit() throws {
        let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Sources/OrreryUI/Kit")
        let files = try FileManager.default.contentsOfDirectory(at: root, includingPropertiesForKeys: nil).filter { $0.pathExtension == "swift" }
        XCTAssertFalse(files.isEmpty)
        for f in files {
            let text = try String(contentsOf: f, encoding: .utf8)
            XCTAssertFalse(text.contains("theme.id =="), f.lastPathComponent)
            XCTAssertFalse(text.contains("theme.id.rawValue =="), f.lastPathComponent)
        }
    }
}
