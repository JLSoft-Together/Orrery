import XCTest
@testable import OrreryUI

final class DiffViewMetricsTests: XCTestCase {
    func row(_ id: String, _ text: String, block: Int?, first: Bool = false) -> DiffViewItem {
        .row(DiffViewRow(line: CodeLine(id: id.hashValue, gutter: "1", text: text), block: block, firstInBlock: first, rowID: id))
    }

    func testScrollTargetPrefersFirstRowOfBlock() {
        let items: [DiffViewItem] = [row("a", "x", block: nil), .fold(id: "f", key: "0:1", count: 4), row("b", "y", block: 1), row("c", "z", block: 1, first: true)]
        XCTAssertEqual(DiffViewMetrics.scrollTarget(items, block: 1), "c")
        XCTAssertNil(DiffViewMetrics.scrollTarget(items, block: 5))
    }

    func testBlockRowsAndCopyText() {
        let items: [DiffViewItem] = [row("a", "one", block: 0, first: true), .gap(id: "g1", hunk: 1), row("b", "two", block: 0), row("c", "three", block: 1)]
        let rows = DiffViewMetrics.blockRows(items, block: 0)
        XCTAssertEqual(rows.count, 2)
        XCTAssertEqual(DiffViewMetrics.copyText(rows), "one\ntwo")
    }

    func testIdentifiableIDs() {
        XCTAssertEqual(DiffViewItem.gap(id: "g2", hunk: 2).id, "g2")
        XCTAssertEqual(DiffViewItem.fold(id: "f0:3", key: "0:3", count: 9).id, "f0:3")
    }

    func testGutterWidthGrowsWithAction() {
        XCTAssertGreaterThan(CodeRowMetrics.gutterWidth(twoGutters: true, action: DiffViewMetrics.actionWidth), CodeRowMetrics.gutterWidth(twoGutters: true))
    }
}
