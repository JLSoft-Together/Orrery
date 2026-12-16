import XCTest
@testable import AppShell
@preconcurrency import OrreryFFI

final class LifecycleTests: XCTestCase {
    func testQuitWaitsForTheCoreOnlyOnce() {
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: true), .later)
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: false), .now)
        XCTAssertEqual(CoreLifecycle.decide(quitting: true, hasHost: true), .ignore)
    }
}
