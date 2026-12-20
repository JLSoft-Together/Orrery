import XCTest
import OrreryBridge
@testable import OrreryUI

final class SplitDiffModelTests: XCTestCase {
    static let text = "--- a/a\n+++ b/a\n@@ -1,6 +1,8 @@\n a\n b\n-old one\n-old two\n+new one\n+new two\n+new three\n+new four\n c\n d\n"

    func split(align: Bool) -> DiffSplit {
        DiffCore.split(Self.text, options: DiffOptions(collapse: false, align: align))
    }

    func testSyncMapsThroughFragment() {
        let s = split(align: false)
        XCTAssertEqual(s.left.count, 6)
        XCTAssertEqual(s.right.count, 8)
        let top = SplitSync.target(fromLeft: true, offset: 0, viewport: 100, frags: s.frags, leftRows: s.left.count, rightRows: s.right.count)
        XCTAssertEqual(top, 12, accuracy: 0.5)
        let end = SplitSync.target(fromLeft: false, offset: 1000, viewport: 40, frags: s.frags, leftRows: s.left.count, rightRows: s.right.count)
        XCTAssertLessThanOrEqual(end, max(Double(s.left.count) * Double(SplitDiffMetrics.rowHeight) - 40, 0))
        XCTAssertGreaterThanOrEqual(end, 0)
    }

    func testAlignedKeepsOffsets() {
        let s = split(align: true)
        XCTAssertEqual(s.left.count, s.right.count)
        let t = SplitSync.target(fromLeft: true, offset: 36, viewport: 72, frags: s.frags, leftRows: s.left.count, rightRows: s.right.count)
        XCTAssertEqual(t, 36, accuracy: 0.001)
    }

    func testBlockTopCentersAndClamps() {
        let s = split(align: true)
        let top = SplitSync.blockTop(s.frags[0], left: true, viewport: 54, rows: s.left.count)
        XCTAssertGreaterThanOrEqual(top, 0)
        XCTAssertLessThanOrEqual(top, Double(s.left.count) * Double(SplitDiffMetrics.rowHeight))
        XCTAssertEqual(SplitSync.clamp(-5, rows: 3, viewport: 100, lineHeight: 18), 0)
        XCTAssertEqual(SplitSync.clamp(500, rows: 20, viewport: 100, lineHeight: 18), 260)
    }

    func testHitFindsFragmentByY() {
        let s = split(align: false)
        let f = s.frags[0]
        let y = (Double(f.l1Start) + 0.5) * Double(SplitDiffMetrics.rowHeight)
        XCTAssertEqual(SplitHit.frag(atY: y, frags: s.frags, top1: 0, top2: 0)?.block, 0)
        XCTAssertNil(SplitHit.frag(atY: -40, frags: s.frags, top1: 0, top2: 0))
    }

    func testSvgPathParsesConnector() {
        let s = split(align: false)
        let d = DiffCore.connectorPath(s.frags[0], lineHeight: 18, top1: 0, top2: 0, width: 40)
        let path = SvgPath.parse(d)
        XCTAssertFalse(path.isEmpty)
        XCTAssertEqual(path.boundingRect.width, 40, accuracy: 0.5)
        XCTAssertTrue(SvgPath.parse("").isEmpty)
    }

    func testRulerTicksAndRowText() {
        let s = split(align: true)
        let ticks = RulerTick.make(s.frags, rows: max(s.left.count, s.right.count))
        XCTAssertEqual(ticks.count, 1)
        XCTAssertEqual(ticks[0].kind, .modified)
        XCTAssertGreaterThan(ticks[0].height, 0)
        XCTAssertLessThanOrEqual(ticks[0].top + ticks[0].height, 1.0001)
        let line = SplitRowText.line(s.left.first { $0.kind == .removed }!, id: 3, number: 3)
        XCTAssertEqual(line.tone, .removed)
        XCTAssertEqual(line.gutter, "3")
        XCTAssertEqual(SplitRowText.copyText(s.right).components(separatedBy: "\n").count, 8)
    }
}
