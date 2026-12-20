import XCTest
import SwiftUI
@testable import OrreryUI

final class ShellSideInsetsTests: XCTestCase {
    func testCardTouchesRightSidebarWhenShown() {
        XCTAssertEqual(ShellCardInsets.make(railShown: true, statusShown: true, sideShown: true), EdgeInsets(top: 0, leading: 0, bottom: 0, trailing: 0))
        XCTAssertEqual(ShellCardInsets.make(railShown: true, statusShown: true), EdgeInsets(top: 0, leading: 0, bottom: 0, trailing: Dim.Frame.pad))
    }

    func testSideRightTokens() {
        XCTAssertEqual(Dim.SideRight.width, 350)
        XCTAssertEqual(Dim.SideRight.min, 220)
        XCTAssertGreaterThan(Dim.SideRight.max, Dim.SideRight.width)
        XCTAssertEqual(Icon.sidebarRight.rawValue, "sidebar.right")
        XCTAssertEqual(CommandId.sideRight.icon, .sidebarRight)
    }
}
