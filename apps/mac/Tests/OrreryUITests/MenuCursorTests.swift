import XCTest
@testable import OrreryUI

final class MenuCursorTests: XCTestCase {
    func testStepSkipsDisabledAndWraps() {
        let enabled = [true, false, true, true]
        XCTAssertEqual(MenuCursor.step(nil, by: 1, enabled: enabled), 0)
        XCTAssertEqual(MenuCursor.step(nil, by: -1, enabled: enabled), 3)
        XCTAssertEqual(MenuCursor.step(0, by: 1, enabled: enabled), 2)
        XCTAssertEqual(MenuCursor.step(2, by: -1, enabled: enabled), 0)
        XCTAssertEqual(MenuCursor.step(3, by: 1, enabled: enabled), 0)
        XCTAssertEqual(MenuCursor.step(0, by: -1, enabled: enabled), 3)
    }

    func testStepWithNothingEnabledIsNil() {
        XCTAssertNil(MenuCursor.step(nil, by: 1, enabled: []))
        XCTAssertNil(MenuCursor.step(0, by: 1, enabled: [false, false]))
    }

    func testDeferredRunHappensAfterCurrentTurn() {
        var ran = false
        KitMenuDeferred.run { ran = true }
        XCTAssertFalse(ran)
        let done = expectation(description: "ran")
        DispatchQueue.main.async { done.fulfill() }
        wait(for: [done], timeout: 2)
        XCTAssertTrue(ran)
    }
}
