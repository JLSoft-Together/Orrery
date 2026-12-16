import XCTest
@testable import AppShell

final class WindowGeometryTests: XCTestCase {
    let retina = ScreenSpec(frame: CGRect(x: 0, y: 0, width: 1440, height: 900), visible: CGRect(x: 0, y: 0, width: 1440, height: 875), scale: 2)
    let side = ScreenSpec(frame: CGRect(x: 1440, y: 100, width: 1920, height: 1080), visible: CGRect(x: 1440, y: 100, width: 1920, height: 1080), scale: 1)
    let left = ScreenSpec(frame: CGRect(x: -1280, y: 0, width: 1280, height: 720), visible: CGRect(x: -1280, y: 0, width: 1280, height: 720), scale: 1)

    func testPrimaryFlipsYAndDividesByScale() {
        let b = PixelBounds(x: 200, y: 100, width: 1600, height: 1000, maximized: false)
        let f = WindowGeometry.toFrame(b, decoration: 28, screens: [retina])
        XCTAssertEqual(f, CGRect(x: 100, y: 900 - (50 + 528), width: 800, height: 528))
    }

    func testRoundTripOnPrimary() {
        let b = PixelBounds(x: 240, y: 120, width: 1700, height: 900, maximized: false)
        let f = WindowGeometry.toFrame(b, decoration: 28, screens: [retina])!
        XCTAssertEqual(WindowGeometry.fromFrame(f, decoration: 28, maximized: false, screens: [retina]), b)
    }

    func testSecondScreenUsesItsOwnScaleAndPrimaryHeightForFlip() {
        let b = PixelBounds(x: 3000, y: 100, width: 1000, height: 600, maximized: false)
        let screens = [retina, side]
        let f = WindowGeometry.toFrame(b, decoration: 28, screens: screens)!
        XCTAssertEqual(f.minX, 3000)
        XCTAssertEqual(f.size, CGSize(width: 1000, height: 628))
        XCTAssertEqual(f.minY, 900 - (100 + 628))
        XCTAssertEqual(WindowGeometry.fromFrame(f, decoration: 28, maximized: false, screens: screens), b)
    }

    func testScreenLeftOfPrimaryHasNegativeX() {
        let b = PixelBounds(x: -900, y: 200, width: 800, height: 500, maximized: false)
        let screens = [retina, left]
        let f = WindowGeometry.toFrame(b, decoration: 0, screens: screens)!
        XCTAssertEqual(f.minX, -900)
        XCTAssertEqual(WindowGeometry.fromFrame(f, decoration: 0, maximized: false, screens: screens), b)
    }

    func testOffScreenBoundsGiveNilAfterMonitorUnplugged() {
        let b = PixelBounds(x: 5000, y: 100, width: 800, height: 600, maximized: false)
        XCTAssertNil(WindowGeometry.toFrame(b, decoration: 28, screens: [retina]))
        let above = PixelBounds(x: 100, y: -400, width: 800, height: 600, maximized: false)
        XCTAssertNil(WindowGeometry.toFrame(above, decoration: 28, screens: [retina]))
    }

    func testTopToleranceAllowsSlightlyAboveScreen() {
        let b = PixelBounds(x: 100, y: -8, width: 800, height: 600, maximized: false)
        XCTAssertNotNil(WindowGeometry.toFrame(b, decoration: 28, screens: [retina]))
    }

    func testOversizedWindowIsClampedToVisibleArea() {
        let b = PixelBounds(x: 0, y: 0, width: 6000, height: 4000, maximized: false)
        let f = WindowGeometry.toFrame(b, decoration: 28, screens: [retina])!
        XCTAssertEqual(f.width, 1440)
        XCTAssertEqual(f.height, 875)
        XCTAssertEqual(f.maxY, 875)
    }

    func testFramePicksScreenWithLargestOverlap() {
        let frame = CGRect(x: 1300, y: 200, width: 600, height: 400)
        let s = WindowGeometry.screen(for: frame, screens: [retina, side])
        XCTAssertEqual(s, side)
    }

    func testSettingsSizeDecodeClampsAndFallsBack() {
        let visible = CGSize(width: 1000, height: 700)
        XCTAssertEqual(SettingsSize.decode(nil, visible: visible), CGSize(width: 1000, height: 700))
        XCTAssertEqual(SettingsSize.decode("junk", visible: nil), WindowSpec.settings)
        XCTAssertEqual(SettingsSize.decode("100x100", visible: nil), WindowSpec.settingsMin)
        XCTAssertEqual(SettingsSize.decode("900x600", visible: visible), CGSize(width: 900, height: 600))
        XCTAssertEqual(SettingsSize.encode(CGSize(width: 900.4, height: 600.6)), "900x601")
    }

    func testDefaultsPortRoundTrip() {
        let d = UserDefaults(suiteName: "orrery.test.bounds.\(UUID().uuidString)")!
        let port = DefaultsBoundsPort(defaults: d)
        XCTAssertNil(port.load())
        let b = PixelBounds(x: 1, y: 2, width: 3, height: 4, maximized: true)
        port.save(b)
        XCTAssertEqual(port.load(), b)
    }
}
