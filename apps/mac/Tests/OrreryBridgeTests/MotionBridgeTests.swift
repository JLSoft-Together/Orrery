import XCTest
@testable import OrreryBridge

final class MotionBridgeTests: XCTestCase {
    func testEffectiveStoredWinsOverOs() {
        XCTAssertEqual(MotionBridge.effective(stored: "full", osReduced: true), .full)
        XCTAssertEqual(MotionBridge.effective(stored: "off", osReduced: false), .off)
        XCTAssertEqual(MotionBridge.effective(stored: nil, osReduced: true), .reduced)
        XCTAssertEqual(MotionBridge.effective(stored: nil, osReduced: false), .full)
        XCTAssertEqual(MotionBridge.effective(stored: "junk", osReduced: true), .reduced)
    }

    func testOffHasNoMotionAnywhere() {
        for token in MotionToken.allCases { XCTAssertEqual(MotionBridge.tokenMs(.off, token), 0, "\(token)") }
        XCTAssertFalse(MotionBridge.animates(.off))
        XCTAssertFalse(MotionBridge.moves(.off))
        XCTAssertFalse(MotionBridge.moves(.reduced))
        XCTAssertTrue(MotionBridge.moves(.full))
        XCTAssertFalse(MotionBridge.spinnerFrame(.off, elapsedMs: 300).rotating)
        XCTAssertFalse(MotionBridge.spinnerFrame(.reduced, elapsedMs: 300).rotating)
        XCTAssertEqual(MotionBridge.bellAngleDeg(.off, elapsedMs: 100), 0)
        XCTAssertEqual(MotionBridge.checkPop(.off, elapsedMs: 0).scale, 1)
    }

    func testFullSpinnerRotatesLinearly() {
        let a = MotionBridge.spinnerFrame(.full, elapsedMs: 0)
        let b = MotionBridge.spinnerFrame(.full, elapsedMs: 300)
        XCTAssertTrue(a.rotating)
        XCTAssertEqual(a.sweepDeg, 270)
        XCTAssertEqual(a.angleDeg, 0)
        XCTAssertEqual(b.angleDeg, 90, accuracy: 0.01)
    }

    func testTokensGrowAndEaseEndsAreFixed() {
        XCTAssertGreaterThan(MotionBridge.tokenMs(.full, .slow), MotionBridge.tokenMs(.full, .fast))
        for ease in MotionEase.allCases {
            XCTAssertEqual(MotionBridge.easePoints(ease).count, 4)
            XCTAssertEqual(MotionBridge.easeValue(ease, 0), 0, accuracy: 0.001)
            XCTAssertEqual(MotionBridge.easeValue(ease, 1), 1, accuracy: 0.001)
        }
    }

    func testSkyLayersAndRasterize() throws {
        XCTAssertTrue(MotionBridge.skyLayers(starsOn: false, dark: true).isEmpty)
        let layers = MotionBridge.skyLayers(starsOn: true, dark: true)
        XCTAssertEqual(layers.count, 3)
        let first = try XCTUnwrap(layers.first)
        let tile = try XCTUnwrap(MotionBridge.skyRasterize(layer: first.name, scale: 2))
        XCTAssertEqual(tile.width, first.tileW * 2)
        XCTAssertEqual(tile.height, first.tileH * 2)
        XCTAssertEqual(tile.rgba.count, tile.width * tile.height * 4)
        XCTAssertTrue(tile.rgba.contains { $0 != 0 })
        let grid = try XCTUnwrap(MotionBridge.skyTileGrid(widthPx: 1000, heightPx: 600, layer: first.name, scale: 2))
        XCTAssertEqual(grid.cols, (1000 + first.tileW * 2 - 1) / (first.tileW * 2))
        XCTAssertNil(MotionBridge.skyRasterize(layer: "nope", scale: 1))
    }
}
