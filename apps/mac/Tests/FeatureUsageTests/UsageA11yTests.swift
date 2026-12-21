import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureUsage

final class UsageA11yTests: XCTestCase {
    private func project(unpriced: Int, cost: Double) -> CoreProjectRow {
        CoreProjectRow(
            id: "/w/app", folders: 1, drive: "/", tokens: 1200, value: 1200, models: 2, activeDays: 3, lastDay: "2026-12-16",
            row: CoreUsageRow(id: "/w/app", messages: 1, input: 1200, output: 0, cacheRead: 0, cacheWrite: 0, cost: cost), unpriced: unpriced
        )
    }

    func testProjectValueNamesEveryColumn() {
        let v = UsageA11y.projectValue(project(unpriced: 0, cost: 1.5))
        for col in ["tokens", "cost", "models", "days", "last"] {
            XCTAssertTrue(v.contains(L.s("usage.col.\(col)") + ":"), col)
        }
        XCTAssertTrue(v.contains("$1.50"))
    }

    func testUnpricedCostIsSpokenAsNoPrice() {
        XCTAssertTrue(UsageA11y.projectValue(project(unpriced: 2, cost: 0)).contains(L.s("usage.noPrice")))
        XCTAssertTrue(UsageA11y.modelValue(value: "10", unpriced: true).contains(L.s("usage.noPrice")))
        XCTAssertEqual(UsageA11y.modelValue(value: "10", unpriced: false), "10")
    }

    func testSortValueOnlyForActiveColumn() {
        XCTAssertEqual(UsageA11y.sortValue(active: false, ascending: true), "")
        XCTAssertEqual(UsageA11y.sortValue(active: true, ascending: true), L.s("usage.sort.asc"))
        XCTAssertEqual(UsageA11y.sortValue(active: true, ascending: false), L.s("usage.sort.desc"))
        XCTAssertNotEqual(L.s("usage.sort.asc"), "usage.sort.asc")
    }
}
