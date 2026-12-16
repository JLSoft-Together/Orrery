import XCTest
import OrreryBridge
@testable import OrreryUI

final class MemoryZoom: ZoomStore, @unchecked Sendable {
    private let lock = NSLock()
    private var level: Double
    private(set) var saves: [Double] = []

    init(_ level: Double = 0) { self.level = level }

    func load() -> Double {
        lock.lock()
        defer { lock.unlock() }
        return level
    }

    func save(_ value: Double) {
        lock.lock()
        level = value
        saves.append(value)
        lock.unlock()
    }
}

struct DiskZoom: ZoomStore {
    let core: CoreZoomStore

    func load() -> Double { core.load() }

    func save(_ level: Double) { core.save(level) }
}

@MainActor
final class ZoomStoreTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "zoom-\(UUID().uuidString)")! }

    func testSharedValueWinsAndOldKeyIsDropped() {
        let d = defaults()
        d.set(1.5, forKey: "ccm.zoom")
        let mem = MemoryZoom(2)
        let s = ThemeStore(defaults: d, zoomStore: mem)
        XCTAssertEqual(s.zoom, 2)
        XCTAssertNil(d.object(forKey: "ccm.zoom"))
        XCTAssertTrue(mem.saves.isEmpty)
    }

    func testOldValueMigratesOnceWhenSharedIsEmpty() {
        let d = defaults()
        d.set(1.5, forKey: "ccm.zoom")
        let mem = MemoryZoom(0)
        let s = ThemeStore(defaults: d, zoomStore: mem)
        XCTAssertEqual(s.zoom, 1.5)
        XCTAssertEqual(mem.saves, [1.5])
        XCTAssertNil(d.object(forKey: "ccm.zoom"))
        XCTAssertEqual(ThemeStore(defaults: d, zoomStore: mem).zoom, 1.5)
        XCTAssertEqual(mem.saves, [1.5])
    }

    func testOldValueIsClamped() {
        let d = defaults()
        d.set(9.0, forKey: "ccm.zoom")
        XCTAssertEqual(ThemeStore(defaults: d, zoomStore: MemoryZoom(0)).zoom, 3)
    }

    func testApplyZoomWritesSharedStoreNotDefaults() {
        let d = defaults()
        let mem = MemoryZoom(0)
        let s = ThemeStore(defaults: d, zoomStore: mem)
        XCTAssertEqual(s.applyZoom(.zoomIn), 110)
        XCTAssertEqual(mem.saves, [0.5])
        XCTAssertNil(d.object(forKey: "ccm.zoom"))
        XCTAssertEqual(s.applyZoom(.reset), 100)
        XCTAssertEqual(mem.saves, [0.5, 0])
    }

    func testWithoutStoreKeepsUserDefaults() {
        let d = defaults()
        let s = ThemeStore(defaults: d)
        s.applyZoom(.zoomIn)
        XCTAssertEqual(d.double(forKey: "ccm.zoom"), 0.5)
    }

    func testRoundTripThroughShellAppearanceFile() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("zoom-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let core = CoreZoomStore(dataDir: dir.path)
        XCTAssertEqual(core.load(), 0)
        XCTAssertEqual(core.save(1.5), 1.5)
        XCTAssertEqual(core.save(9), 3)
        let s = ThemeStore(defaults: defaults(), zoomStore: DiskZoom(core: core))
        XCTAssertEqual(s.zoom, 3)
        s.applyZoom(.zoomOut)
        XCTAssertEqual(CoreZoomStore(dataDir: dir.path).load(), 2.5)
        let raw = try String(contentsOf: dir.appendingPathComponent("shell-appearance.json"), encoding: .utf8)
        XCTAssertTrue(raw.contains("\"zoom\": 2.5"))
    }
}
