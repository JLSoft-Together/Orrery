import XCTest
import OrreryBridge
@testable import OrreryUI

final class TabFlashTests: XCTestCase {
    func testFlashesOnEnteringAskedDoneFailed() {
        XCTAssertTrue(TabFlash.shouldFlash(from: .working, to: .waiting))
        XCTAssertTrue(TabFlash.shouldFlash(from: .working, to: .done))
        XCTAssertTrue(TabFlash.shouldFlash(from: .working, to: .error))
        XCTAssertTrue(TabFlash.shouldFlash(from: nil, to: .waiting))
    }

    func testNoFlashForOtherOrUnchangedStatus() {
        XCTAssertFalse(TabFlash.shouldFlash(from: .waiting, to: .waiting))
        XCTAssertFalse(TabFlash.shouldFlash(from: .waiting, to: .working))
        XCTAssertFalse(TabFlash.shouldFlash(from: .done, to: .idle))
        XCTAssertFalse(TabFlash.shouldFlash(from: .working, to: nil))
        XCTAssertFalse(TabFlash.shouldFlash(from: .working, to: .stale))
    }

    func testStaticHoldIsOneSecond() {
        XCTAssertEqual(TabFlash.staticHoldSeconds, 1.0)
    }
}
