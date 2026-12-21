import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureUsage

@MainActor
final class UsageColumnsTests: XCTestCase {
    func testResizeClampsToMinAndMax() {
        var w = UsageColumnWidths()
        let base = UsageColumnWidths.defaults[.tokens]!
        w.resize(.tokens, to: 1)
        XCTAssertEqual(w.width(.tokens), UsageColumnWidths.minWidth)
        w.resize(.tokens, to: 10_000)
        XCTAssertEqual(w.width(.tokens), base * UsageColumnWidths.maxFactor)
        XCTAssertFalse(w.isDefault)
    }

    func testNameColumnStaysFlexible() {
        var w = UsageColumnWidths()
        XCTAssertNil(w.width(.name))
        w.resize(.name, to: 300)
        XCTAssertNil(w.width(.name))
    }

    func testTotalFixedLeavesRoomForName() {
        var w = UsageColumnWidths()
        for k in UsageColumnWidths.defaults.keys { w.resize(k, to: 10_000) }
        XCTAssertLessThan(w.totalFixed + UsageColumnWidths.nameMin, 900)
    }

    func testFittedKeepsNameColumnAtMinForAnyWidth() {
        let gap = Space.sm
        var w = UsageColumnWidths()
        for k in UsageColumnWidths.defaults.keys { w.resize(k, to: 10_000) }
        for available in stride(from: CGFloat(480), through: 1400, by: 20) {
            let f = w.fitted(available: available, gap: gap)
            let nameRoom = available - f.totalFixed - gap * 5
            XCTAssertGreaterThanOrEqual(nameRoom, UsageColumnWidths.nameMin - 5, "available \(available)")
            for k in UsageColumnWidths.defaults.keys { XCTAssertGreaterThanOrEqual(f.width(k)!, UsageColumnWidths.minWidth) }
        }
    }

    func testFittedLeavesWideWindowUntouched() {
        let w = UsageColumnWidths()
        XCTAssertEqual(w.fitted(available: 2000, gap: Space.sm), w)
    }

    func testResizeWithAvailableCapsToContainer() {
        for available in [CGFloat(520), 700, 900, 1200] {
            var w = UsageColumnWidths()
            w.resize(.tokens, to: 10_000, available: available, gap: Space.sm)
            let others = w.totalFixed - w.width(.tokens)!
            let cap = max(UsageColumnWidths.minWidth, UsageColumnWidths.budget(available: available, gap: Space.sm) - others)
            XCTAssertLessThanOrEqual(w.width(.tokens)!, max(cap, UsageColumnWidths.minWidth), "available \(available)")
        }
        var big = UsageColumnWidths()
        big.resize(.tokens, to: 10_000, available: 4000, gap: Space.sm)
        XCTAssertEqual(big.width(.tokens), UsageColumnWidths.defaults[.tokens]! * UsageColumnWidths.maxFactor)
    }

    func testResetRestoresDefaults() {
        var w = UsageColumnWidths()
        w.nudge(.cost, by: UsageColumnWidths.step)
        XCTAssertFalse(w.isDefault)
        w.reset()
        XCTAssertTrue(w.isDefault)
    }

    func testEncodeDecodeRoundTrip() {
        var w = UsageColumnWidths()
        w.resize(.days, to: 70)
        let back = UsageColumnWidths.decode(w.encoded())
        XCTAssertEqual(back, w)
        XCTAssertTrue(UsageColumnWidths.decode(Data("junk".utf8)).isDefault)
        XCTAssertTrue(UsageColumnWidths.decode(nil).isDefault)
    }

    func testModelPersistsWidths() {
        let d = UserDefaults(suiteName: "usage-cols-\(UUID().uuidString)")!
        let m = UsageModel(defaults: d)
        m.columns.resize(.last, to: 90)
        XCTAssertEqual(UsageModel(defaults: d).columns.width(.last), 90)
    }

    func testLoadStateFromConnection() {
        XCTAssertEqual(UsageLoadState.of(hasUsage: true, connection: .offline(retryIn: 3)), .ready)
        XCTAssertEqual(UsageLoadState.of(hasUsage: false, connection: .connecting), .loading)
        XCTAssertEqual(UsageLoadState.of(hasUsage: false, connection: .offline(retryIn: 3)), .failed)
        XCTAssertEqual(UsageLoadState.of(hasUsage: false, connection: .live), .loading)
        XCTAssertEqual(UsageLoadState.of(hasUsage: false, connection: .live, timedOut: true), .failed)
        XCTAssertEqual(UsageLoadState.of(hasUsage: true, connection: .live, timedOut: true), .ready)
        XCTAssertEqual(UsageLoadState.of(hasUsage: false, connection: .fixture), .empty)
    }

    func testPickerSizeExpandsWithinBounds() {
        let bounds = CGSize(width: 1200, height: 800)
        let small = UsagePickerSize.size(expanded: false, in: bounds)
        let big = UsagePickerSize.size(expanded: true, in: bounds)
        XCTAssertEqual(small, UsagePickerSize.compact)
        XCTAssertGreaterThan(big.width, small.width)
        XCTAssertGreaterThan(big.height, small.height)
        XCTAssertLessThanOrEqual(big.width, bounds.width)
        XCTAssertLessThanOrEqual(big.height, bounds.height)
        let tiny = UsagePickerSize.size(expanded: false, in: CGSize(width: 300, height: 300))
        XCTAssertLessThanOrEqual(tiny.width, 300)
    }
}

final class UsagePageTests: XCTestCase {
    func testClampsAndSlices() {
        let rows = Array(0..<40)
        let p = UsagePage(index: 9, total: rows.count)
        XCTAssertEqual(p.count, 3)
        XCTAssertEqual(p.index, 2)
        XCTAssertEqual(p.slice(rows), Array(30..<40))
        XCTAssertTrue(p.hasPrev)
        XCTAssertFalse(p.hasNext)
    }

    func testEmptyAndSingle() {
        let p = UsagePage(index: 0, total: 0)
        XCTAssertTrue(p.isSingle)
        XCTAssertEqual(p.slice([Int]()), [])
        XCTAssertTrue(UsagePage(index: 0, total: UsagePage.size).isSingle)
        XCTAssertFalse(UsagePage(index: 0, total: UsagePage.size + 1).isSingle)
    }

    func testFirstPage() {
        let p = UsagePage(index: -3, total: 20)
        XCTAssertEqual(p.index, 0)
        XCTAssertEqual(p.slice(Array(0..<20)), Array(0..<15))
        XCTAssertFalse(p.hasPrev)
        XCTAssertTrue(p.hasNext)
    }

    func testPageIndexResetsWhenRowsChange() {
        XCTAssertEqual(UsagePage.index(keeping: 2, old: ["a", "b"], new: ["a", "b"]), 2)
        XCTAssertEqual(UsagePage.index(keeping: 2, old: ["a", "b"], new: ["a"]), 0)
        XCTAssertEqual(UsagePage.index(keeping: 0, old: [], new: ["a"]), 0)
    }
}
