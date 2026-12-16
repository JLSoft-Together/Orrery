import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
final class MotionUITests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "orrery.motion.\(UUID().uuidString)")! }

    func testDefaultFollowsOsAndAppSettingWins() {
        let d = defaults()
        let store = ThemeStore(defaults: d, osReducedMotion: true)
        XCTAssertEqual(store.motion, .reduced)
        store.motionPref = .full
        XCTAssertEqual(store.motion, .full)
        XCTAssertEqual(d.string(forKey: ThemeStore.motionKey), "full")
        store.motionPref = .off
        store.setOsReducedMotion(false)
        XCTAssertEqual(store.motion, .off)
        store.motionPref = nil
        XCTAssertEqual(store.motion, .full)
        XCTAssertNil(d.string(forKey: ThemeStore.motionKey))
    }

    func testStoredPrefIsReadOnInit() {
        let d = defaults()
        d.set("off", forKey: ThemeStore.motionKey)
        XCTAssertEqual(ThemeStore(defaults: d, osReducedMotion: false).motion, .off)
    }

    func testOffYieldsNoAnimationAndNoShift() {
        XCTAssertNil(Motion.animation(.off, .base))
        XCTAssertNil(Motion.animation(.off, .slow, ease: .enter))
        XCTAssertNotNil(Motion.animation(.full, .base))
        XCTAssertEqual(Motion.shift(.off), 0)
        XCTAssertEqual(Motion.shift(.reduced), 0)
        XCTAssertEqual(Motion.shift(.full), 8)
        XCTAssertEqual(Motion.seconds(.off, .signal), 0)
    }

    func testStarsOnlyForStarThemes() {
        XCTAssertTrue(ThemeStore(defaults: defaults(), override: "galaxy").starsOn)
        XCTAssertFalse(ThemeStore(defaults: defaults(), override: "orrery-dark").starsOn)
    }

    func testSkyTileCacheRasterizesOncePerLayerAndScale() throws {
        SkyTileCache.reset()
        let layers = MotionBridge.skyLayers(starsOn: true, dark: true)
        for _ in 0..<5 {
            for l in layers { XCTAssertNotNil(SkyTileCache.image(layer: l.name, scale: 2)) }
        }
        XCTAssertEqual(SkyTileCache.buildCount, layers.count)
        _ = SkyTileCache.image(layer: layers[0].name, scale: 1)
        XCTAssertEqual(SkyTileCache.buildCount, layers.count + 1)
        let img = try XCTUnwrap(SkyTileCache.image(layer: layers[0].name, scale: 2))
        XCTAssertEqual(img.width, layers[0].tileW * 2)
        XCTAssertEqual(SkyTileCache.clamp(0.5), 1)
        XCTAssertEqual(SkyTileCache.clamp(2), 2)
        XCTAssertEqual(SkyTileCache.clamp(9), 4)
    }

    func testSkyPlanTilesWindowAndIsEmptyWhenOff() {
        XCTAssertTrue(SkyPlan.quads(size: CGSize(width: 800, height: 600), scale: 2, starsOn: false, dark: true).isEmpty)
        XCTAssertTrue(SkyPlan.quads(size: .zero, scale: 2, starsOn: true, dark: true).isEmpty)
        let quads = SkyPlan.quads(size: CGSize(width: 800, height: 600), scale: 2, starsOn: true, dark: true)
        XCTAssertFalse(quads.isEmpty)
        for l in MotionBridge.skyLayers(starsOn: true, dark: true) {
            let mine = quads.filter { $0.layer == l.name }
            XCTAssertGreaterThanOrEqual(mine.map(\.rect.maxX).max() ?? 0, 800)
            XCTAssertGreaterThanOrEqual(mine.map(\.rect.maxY).max() ?? 0, 600)
            XCTAssertEqual(mine.first?.rect.size, CGSize(width: l.tileW, height: l.tileH))
        }
    }
}
