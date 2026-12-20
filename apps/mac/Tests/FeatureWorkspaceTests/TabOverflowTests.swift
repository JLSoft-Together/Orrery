import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class TabOverflowTests: XCTestCase {
    private func plan(_ count: Int, active: Int? = 0, width: CGFloat) -> TabOverflow {
        TabOverflow.plan(count: count, active: active, width: width, minTab: 88, gap: 6, chip: 44)
    }

    func testFitsKeepsEverythingVisible() {
        let p = plan(3, width: 300)
        XCTAssertEqual(p.visible, [0, 1, 2])
        XCTAssertTrue(p.hidden.isEmpty)
        XCTAssertFalse(p.isOverflowing)
    }

    func testUnknownWidthShowsAll() {
        XCTAssertEqual(plan(9, width: 0).visible.count, 9)
        XCTAssertTrue(plan(0, active: nil, width: 400).visible.isEmpty)
    }

    func testOverflowHidesTailAndReservesChip() {
        let p = plan(8, width: 400)
        XCTAssertEqual(p.visible, [0, 1, 2])
        XCTAssertEqual(p.hidden, [3, 4, 5, 6, 7])
        XCTAssertLessThanOrEqual(CGFloat(p.visible.count) * 94 - 6 + 50, 400)
    }

    func testActiveTabNeverHidden() {
        let p = plan(8, active: 6, width: 400)
        XCTAssertTrue(p.visible.contains(6))
        XCTAssertEqual(p.visible, [0, 1, 6])
        XCTAssertEqual(Set(p.visible).union(p.hidden), Set(0..<8))
    }

    func testAlwaysAtLeastOneVisible() {
        let p = plan(5, active: 3, width: 40)
        XCTAssertEqual(p.visible, [3])
        XCTAssertEqual(p.hidden, [0, 1, 2, 4])
    }

    func testChipToneFollowsMostUrgentHiddenStatus() {
        XCTAssertEqual(TabOverflowTone.tone([nil, .working]), .secondary)
        XCTAssertEqual(TabOverflowTone.tone([.working, .waiting]), .status(.waiting))
        XCTAssertEqual(TabOverflowTone.tone([.waiting, .error]), .status(.error))
    }
}
