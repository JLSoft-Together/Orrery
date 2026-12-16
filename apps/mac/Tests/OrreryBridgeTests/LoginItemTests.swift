import XCTest
@testable import OrreryBridge

final class FakeLaunchAgent: LaunchAgentApi, @unchecked Sendable {
    var on = false
    var calls: [String] = []
    var fail = false

    func state() -> Bool { on }

    func enable() throws {
        calls.append("enable")
        if fail { throw NSError(domain: "t", code: 1) }
        on = true
    }

    func disable() throws {
        calls.append("disable")
        on = false
    }
}

final class FakeLegacyLogin: LegacyLoginService, @unchecked Sendable {
    var isRegistered: Bool
    var unregistered = 0

    init(_ registered: Bool) { isRegistered = registered }

    func unregister() throws {
        unregistered += 1
        isRegistered = false
    }
}

final class LoginItemTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "orrery.test.login.\(UUID().uuidString)")! }

    func service(_ agent: FakeLaunchAgent, _ legacy: FakeLegacyLogin = FakeLegacyLogin(false), packaged: Bool = true) -> LoginItemService {
        LoginItemService(agent: agent, legacy: legacy, packaged: { packaged }, log: { _ in })
    }

    func testSetCallsFfiAndReturnsState() {
        let a = FakeLaunchAgent()
        let s = service(a)
        XCTAssertEqual(s.get(), false)
        XCTAssertEqual(s.set(true), true)
        XCTAssertEqual(s.set(false), false)
        XCTAssertEqual(a.calls, ["enable", "disable"])
    }

    func testUnpackagedReturnsNilAndSkipsFfi() {
        let a = FakeLaunchAgent()
        let s = service(a, packaged: false)
        XCTAssertNil(s.get())
        XCTAssertNil(s.set(true))
        XCTAssertTrue(a.calls.isEmpty)
    }

    func testFailureKeepsRealState() {
        let a = FakeLaunchAgent()
        a.fail = true
        XCTAssertEqual(service(a).set(true), false)
    }

    func testRetireMigratesLegacyOnceAndKeepsPreference() {
        let a = FakeLaunchAgent()
        let l = FakeLegacyLogin(true)
        let d = defaults()
        let s = service(a, l)
        s.retireLegacy(defaults: d)
        XCTAssertEqual(l.unregistered, 1)
        XCTAssertTrue(a.on)
        XCTAssertTrue(d.bool(forKey: LoginItemService.retiredKey))
        l.isRegistered = true
        s.retireLegacy(defaults: d)
        XCTAssertEqual(l.unregistered, 1)
    }

    func testRetireWithoutLegacyDoesNotEnable() {
        let a = FakeLaunchAgent()
        let d = defaults()
        service(a).retireLegacy(defaults: d)
        XCTAssertFalse(a.on)
        XCTAssertTrue(d.bool(forKey: LoginItemService.retiredKey))
    }

    func testRetireRetriesWhenEnableFails() {
        let a = FakeLaunchAgent()
        a.fail = true
        let l = FakeLegacyLogin(true)
        let d = defaults()
        service(a, l).retireLegacy(defaults: d)
        XCTAssertEqual(l.unregistered, 0)
        XCTAssertFalse(d.bool(forKey: LoginItemService.retiredKey))
    }
}
