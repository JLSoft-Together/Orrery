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
        XCTAssertEqual(p.visible, [4, 5, 6])
        XCTAssertEqual(p.hidden, [0, 1, 2, 3, 7])
        XCTAssertEqual(Set(p.visible).union(p.hidden), Set(0..<8))
    }

    func testVisibleKeepsOriginalOrderAndCount() {
        for active in 0..<8 {
            let p = plan(8, active: active, width: 400)
            XCTAssertEqual(p.visible.count, 3)
            XCTAssertEqual(p.visible, p.visible.sorted())
            XCTAssertTrue(p.visible.contains(active))
            XCTAssertEqual(p.visible.last! - p.visible.first!, 2)
        }
    }

    func testCapacityFromWidthDividedByTabMin() {
        XCTAssertEqual(plan(20, active: 0, width: 1280).visible.count, (1280 - 44 - 6 + 6) / 94)
        XCTAssertEqual(plan(20, active: 0, width: 600).visible.count, (600 - 44 - 6 + 6) / 94)
        XCTAssertEqual(plan(20, active: 19, width: 600).visible.last, 19)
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

final class TabOverflowChipStatusTests: XCTestCase {
    func testStatusIconOnlyForWaitingOrError() {
        XCTAssertEqual(TabOverflowTone.status(.status(.waiting)), SessionStatus.waiting)
        XCTAssertEqual(TabOverflowTone.status(.status(.error)), .error)
        XCTAssertNil(TabOverflowTone.status(.status(.working)))
        XCTAssertNil(TabOverflowTone.status(.secondary))
    }
}
