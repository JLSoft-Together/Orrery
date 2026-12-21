import XCTest
import OrreryBridge
@testable import FeatureSettings

final class FakeLevelPort: NotifyLevelPort, @unchecked Sendable {
    private let lock = NSLock()
    private var value: String?
    private var saved: [String] = []
    private let available: Bool

    init(core: String?, available: Bool = true) {
        value = core
        self.available = available
    }

    var saves: [String] { lock.withLock { saved } }
    var stored: String? { lock.withLock { value } }

    func load() async -> String? { available ? lock.withLock { value ?? "" } : nil }

    func save(_ raw: String) async -> Bool {
        lock.withLock {
            value = raw
            saved.append(raw)
        }
        return true
    }
}

final class NotifyLevelCoreTests: XCTestCase {
    @MainActor
    func suite() -> UserDefaults {
        let name = "notify-level-core-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        return d
    }

    @MainActor
    func testLegacyValueMigratesOnceIntoCoreAndIsRemoved() async {
        let d = suite()
        d.set(#"{"/w/app":"waiting"}"#, forKey: "ccm.notify.projects")
        let port = FakeLevelPort(core: nil)
        let store = NotifyLevelStore(defaults: d)
        await store.attach(port)
        XCTAssertEqual(port.stored, #"{"/w/app":"waiting"}"#)
        XCTAssertNil(d.string(forKey: "ccm.notify.projects"))
        XCTAssertTrue(d.bool(forKey: "ccm.mac.notify.projects.migrated.v1"))
        XCTAssertEqual(store.level(for: "/w/app"), .waiting)
        let again = NotifyLevelStore(defaults: d)
        XCTAssertEqual(again.level(for: "/w/app"), .all)
        await again.attach(port)
        XCTAssertEqual(again.level(for: "/w/app"), .waiting)
        XCTAssertEqual(port.saves.count, 1)
    }

    @MainActor
    func testCoreValueWinsOverLegacy() async {
        let d = suite()
        d.set(#"{"/w/app":"off"}"#, forKey: "ccm.notify.projects")
        let port = FakeLevelPort(core: #"{"/w/app":"waiting"}"#)
        let store = NotifyLevelStore(defaults: d)
        await store.attach(port)
        XCTAssertEqual(store.level(for: "/w/app"), .waiting)
        XCTAssertTrue(port.saves.isEmpty)
        XCTAssertNil(d.string(forKey: "ccm.notify.projects"))
    }

    @MainActor
    func testSetAfterAttachWritesThroughCoreNotDefaults() async throws {
        let d = suite()
        let port = FakeLevelPort(core: nil)
        let store = NotifyLevelStore(defaults: d)
        await store.attach(port)
        store.set(.off, root: "/w/app")
        try await Task.sleep(nanoseconds: 100_000_000)
        XCTAssertEqual(port.stored, #"{"\/w\/app":"off"}"#.replacingOccurrences(of: "\\/", with: "/"))
        XCTAssertNil(d.string(forKey: "ccm.notify.projects"))
        XCTAssertFalse(store.allows("/w/app", kind: "done"))
        XCTAssertTrue(store.allows("/w/app", kind: "security"))
    }

    @MainActor
    func testChangeBeforeCoreBootBeatsCoreAndIsSaved() async {
        let d = suite()
        let port = FakeLevelPort(core: #"{"/w/old":"off"}"#)
        let store = NotifyLevelStore(defaults: d)
        store.set(.waiting, root: "/w/new")
        await store.attach(port)
        XCTAssertEqual(store.level(for: "/w/new"), .waiting)
        XCTAssertEqual(port.saves.count, 1)
    }

    @MainActor
    func testUnavailableCoreKeepsLegacyAndNoMigration() async {
        let d = suite()
        d.set(#"{"/w/app":"off"}"#, forKey: "ccm.notify.projects")
        let store = NotifyLevelStore(defaults: d)
        await store.attach(FakeLevelPort(core: nil, available: false))
        XCTAssertEqual(store.level(for: "/w/app"), .off)
        XCTAssertNotNil(d.string(forKey: "ccm.notify.projects"))
        XCTAssertFalse(d.bool(forKey: "ccm.mac.notify.projects.migrated.v1"))
    }
}
