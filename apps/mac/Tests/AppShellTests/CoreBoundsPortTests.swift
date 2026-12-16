import XCTest
@testable import AppShell

final class FakeAppearanceBounds: AppearanceBoundsApi, @unchecked Sendable {
    var store: [String: PixelBounds] = [:]
    var writes = 0

    func bounds(dataDir: String) -> PixelBounds? { store[dataDir] }

    func setBounds(dataDir: String, _ bounds: PixelBounds) {
        store[dataDir] = bounds
        writes += 1
    }
}

final class CoreBoundsPortTests: XCTestCase {
    let sample = PixelBounds(x: 1, y: 2, width: 3, height: 4, maximized: true)

    func defaults() -> UserDefaults {
        UserDefaults(suiteName: "orrery.test.bounds.\(UUID().uuidString)")!
    }

    func testRoundTripThroughApi() {
        let api = FakeAppearanceBounds()
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: defaults())
        XCTAssertNil(port.load())
        port.save(sample)
        XCTAssertEqual(api.store["/d"], sample)
        XCTAssertEqual(port.load(), sample)
    }

    func testMigratesLegacyDefaultsOnceWhenFileHasNoBounds() throws {
        let d = defaults()
        d.set(try JSONEncoder().encode(sample), forKey: CoreBoundsPort.legacyKey)
        let api = FakeAppearanceBounds()
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: d)
        XCTAssertEqual(port.load(), sample)
        XCTAssertEqual(api.store["/d"], sample)
        XCTAssertNil(d.data(forKey: CoreBoundsPort.legacyKey))
        XCTAssertEqual(port.load(), sample)
        XCTAssertEqual(api.writes, 1)
    }

    func testFileBoundsWinOverLegacy() throws {
        let d = defaults()
        d.set(try JSONEncoder().encode(PixelBounds(x: 9, y: 9, width: 9, height: 9, maximized: false)), forKey: CoreBoundsPort.legacyKey)
        let api = FakeAppearanceBounds()
        api.store["/d"] = sample
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: d)
        XCTAssertEqual(port.load(), sample)
        XCTAssertEqual(api.writes, 0)
    }

    func testWithoutDataDirFallsBackToDefaults() {
        let d = defaults()
        let api = FakeAppearanceBounds()
        let port = CoreBoundsPort(dataDir: "", api: api, defaults: d)
        XCTAssertNil(port.load())
        port.save(sample)
        XCTAssertEqual(port.load(), sample)
        XCTAssertEqual(api.writes, 0)
    }

    func testFfiConversionRoundTripsReal() {
        let dir = NSTemporaryDirectory() + "orrery-bounds-\(UUID().uuidString)"
        try? FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let api = FfiAppearanceBounds()
        XCTAssertNil(api.bounds(dataDir: dir))
        api.setBounds(dataDir: dir, PixelBounds(x: -1200, y: 40, width: 1600, height: 900, maximized: false))
        XCTAssertEqual(api.bounds(dataDir: dir), PixelBounds(x: -1200, y: 40, width: 1600, height: 900, maximized: false))
    }
}

final class FakeLiveBounds: LiveBoundsApi, @unchecked Sendable {
    var look: PixelBounds?
    var sets: [PixelBounds] = []

    func lookBounds() -> PixelBounds? { look }

    func setLookBounds(_ bounds: PixelBounds) {
        look = bounds
        sets.append(bounds)
    }
}

final class CoreBoundsPortLiveTests: XCTestCase {
    let sample = PixelBounds(x: 5, y: 6, width: 700, height: 500, maximized: false)

    func defaults() -> UserDefaults {
        UserDefaults(suiteName: "orrery.test.live.\(UUID().uuidString)")!
    }

    func testRunningCoreGetsSetLookBoundsNotFile() {
        let api = FakeAppearanceBounds()
        let live = FakeLiveBounds()
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: defaults(), live: { live })
        port.save(sample)
        XCTAssertEqual(live.sets, [sample])
        XCTAssertEqual(api.writes, 0)
        XCTAssertEqual(port.load(), sample)
    }

    func testBeforeBootKeepsAppearanceFile() {
        let api = FakeAppearanceBounds()
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: defaults(), live: { nil })
        port.save(sample)
        XCTAssertEqual(api.store["/d"], sample)
    }

    func testLiveWithoutBoundsFallsBackToFile() {
        let api = FakeAppearanceBounds()
        api.store["/d"] = sample
        let live = FakeLiveBounds()
        let port = CoreBoundsPort(dataDir: "/d", api: api, defaults: defaults(), live: { live })
        XCTAssertEqual(port.load(), sample)
    }

    func testFfiLiveConversionRoundTrip() {
        let b = PixelBounds(x: -10, y: 20, width: 800, height: 600, maximized: true)
        XCTAssertEqual(PixelBounds(b.dto), b)
    }
}
