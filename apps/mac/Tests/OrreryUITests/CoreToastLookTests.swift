import XCTest
import OrreryBridge
@testable import OrreryUI

final class CoreToastLookTests: XCTestCase {
    func testEveryKindHasIconAndStatusSoColorIsNeverAlone() {
        for kind in CoreToastKind.allCases {
            XCTAssertNotEqual(CoreToastLook.of(kind).status, .unknown, "\(kind)")
        }
    }

    func testFailureAndWarningMapToTheirStatus() {
        XCTAssertEqual(CoreToastLook.of(.phoneFail).status, .error)
        XCTAssertEqual(CoreToastLook.of(.warning).status, .waiting)
        XCTAssertEqual(CoreToastLook.of(.undo).icon, .undo)
    }
}
