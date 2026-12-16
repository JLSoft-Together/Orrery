import XCTest
@testable import OrreryBridge

final class DiffCoreTests: XCTestCase {
    static let text = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,8 +1,8 @@\n a\n b\n c\n d\n-old line here\n+new line here\n e\n f\n g\n h\n"

    func testInlineBlocksAndWordMarks() {
        let m = DiffCore.inline(Self.text, options: DiffOptions(collapse: false))
        XCTAssertEqual(m.blocks.count, 1)
        XCTAssertEqual(m.blocks[0].kind, .modified)
        XCTAssertEqual(m.added, 1)
        XCTAssertEqual(m.removed, 1)
        let del = m.items.first { $0.kind == .removed }
        XCTAssertEqual(del?.marks, [0..<3])
        XCTAssertEqual(del?.firstInBlock, true)
        XCTAssertEqual(del?.old, 5)
        XCTAssertNil(del?.new)
        XCTAssertEqual(m.firstItem(ofBlock: 0)?.id, del?.id)
        XCTAssertEqual(m.newLine(ofBlock: 0), 5)
    }

    func testHighlightLinesHasNoMarks() {
        let m = DiffCore.inline(Self.text, options: DiffOptions(highlight: .lines, collapse: false))
        XCTAssertTrue(m.items.allSatisfy { $0.marks.isEmpty })
    }

    func testFoldAndExpand() {
        let long = (0..<20).map { " c\($0)\n" }.joined()
        let t = "--- a/x\n+++ b/x\n@@ -1,21 +1,21 @@\n-a\n+b\n\(long)"
        let m = DiffCore.inline(t, options: DiffOptions(highlight: .lines))
        let fold = m.items.first { $0.kind == .fold }
        XCTAssertEqual(fold?.count, 17)
        XCTAssertEqual(fold?.foldKey, "0:5")
        let open = DiffCore.inline(t, options: DiffOptions(highlight: .lines), expanded: ["0:5"])
        XCTAssertFalse(open.items.contains { $0.kind == .fold })
        XCTAssertEqual(open.items.count, 22)
    }

    func testMarksUseCharacterOffsetsForNonBmp() {
        let t = "--- a/x\n+++ b/x\n@@ -1,1 +1,1 @@\n-a😀 old\n+a😀 new\n"
        let m = DiffCore.inline(t, options: DiffOptions(collapse: false))
        let add = m.items.first { $0.kind == .added }
        XCTAssertEqual(add?.text, "a😀 new")
        XCTAssertEqual(add?.marks, [3..<6])
    }

    func testBlockPatch() throws {
        let p = try XCTUnwrap(DiffCore.blockPatch(Self.text, highlight: .words, block: 0))
        XCTAssertTrue(p.contains("@@ -2,7 +2,7 @@"))
        XCTAssertTrue(p.contains("-old line here"))
        XCTAssertNil(DiffCore.blockPatch(Self.text, highlight: .words, block: 3))
    }

    func testSplitAlignAndMapRow() {
        let t = "--- a/a\n+++ b/a\n@@ -1,4 +1,5 @@\n a\n-old one\n-old two\n+new one\n+new two\n+new three\n b\n"
        let s = DiffCore.split(t, options: DiffOptions(collapse: false, align: true))
        XCTAssertEqual(s.left.count, s.right.count)
        XCTAssertEqual(s.frags.count, 1)
        XCTAssertEqual(s.left.filter { $0.kind == .pad }.count, 1)
        XCTAssertEqual(s.left.first { $0.kind == .removed }?.block, 0)
        XCTAssertFalse(s.left.first { $0.kind == .removed }?.marks.isEmpty ?? true)
        XCTAssertEqual(DiffCore.mapRow(0, frags: s.frags, fromLeft: true), 0)
        let path = DiffCore.connectorPath(s.frags[0], lineHeight: 19, top1: 0, top2: 0, width: 40)
        XCTAssertTrue(path.hasPrefix("M0 "))
        XCTAssertEqual(DiffCore.visibleFrags(s.frags, lineHeight: 19, top1: 0, top2: 0, height: 400).count, 1)
        XCTAssertEqual(DiffCore.scrollTop(forRow: 0, lineHeight: 19, clientHeight: 100), 0)
        XCTAssertEqual(DiffCore.midRow(scrollTop: 0, clientHeight: 190, lineHeight: 19), 5)
    }

    func testBinaryAndEmpty() {
        XCTAssertTrue(DiffCore.inline("").items.isEmpty)
        let b = DiffCore.inline("diff --git a/i.png b/i.png\nBinary files a/i.png and b/i.png differ\n")
        XCTAssertTrue(b.items.isEmpty)
    }

    func testBigDiffBuildsQuickly() {
        var t = "--- a/big\n+++ b/big\n@@ -1,20000 +1,20000 @@\n"
        for i in 0..<20_000 { t += i % 7 == 0 ? "-old \(i)\n+new \(i)\n" : " ctx \(i)\n" }
        let start = Date()
        let m = DiffCore.inline(t, options: DiffOptions(collapse: false))
        let elapsed = Date().timeIntervalSince(start)
        XCTAssertGreaterThan(m.items.count, 20_000)
        XCTAssertLessThan(elapsed, 3)
        var sparse = "--- a/big\n+++ b/big\n@@ -1,20000 +1,20000 @@\n"
        for i in 0..<20_000 { sparse += i % 1000 == 0 ? "-old \(i)\n+new \(i)\n" : " ctx \(i)\n" }
        let folded = DiffCore.inline(sparse, options: DiffOptions(collapse: true))
        XCTAssertLessThan(folded.items.count, 400)
        XCTAssertGreaterThan(folded.items.filter { $0.kind == .fold }.count, 15)
    }
}
