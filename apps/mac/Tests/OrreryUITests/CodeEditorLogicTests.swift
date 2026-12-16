import XCTest
@testable import OrreryUI

final class CodeEditorLogicTests: XCTestCase {
    func testLeadingIndent() {
        let t = "fn a() {\n    let x = 1;\n\t\tdeep\n}" as NSString
        XCTAssertEqual(EditorIndent.leading(of: t, at: 0), "")
        XCTAssertEqual(EditorIndent.leading(of: t, at: 15), "    ")
        XCTAssertEqual(EditorIndent.leading(of: t, at: 30), "\t\t")
    }

    func testNewlineKeepsIndentUpToCaret() {
        let t = "    let x = 1;" as NSString
        XCTAssertEqual(EditorIndent.newline(t, caret: t.length), "\n    ")
        XCTAssertEqual(EditorIndent.newline(t, caret: 2), "\n  ")
        XCTAssertEqual(EditorIndent.newline(t, caret: 0), "\n")
        XCTAssertEqual(EditorIndent.newline("" as NSString, caret: 0), "\n")
    }

    func testTabIsFourSpaces() {
        XCTAssertEqual(EditorIndent.tab, "    ")
    }

    func testSmartHomeToggles() {
        let t = "a\n    body" as NSString
        XCTAssertEqual(EditorIndent.smartHome(t, caret: 9), 6)
        XCTAssertEqual(EditorIndent.smartHome(t, caret: 6), 2)
        XCTAssertEqual(EditorIndent.smartHome(t, caret: 2), 6)
        XCTAssertEqual(EditorIndent.smartHome(t, caret: 0), 0)
    }

    func testTypingRunIsOneGroup() {
        var g = UndoGrouper()
        XCTAssertTrue(g.startsGroup(location: 0, oldLength: 0, newLength: 1, marked: false))
        XCTAssertFalse(g.startsGroup(location: 1, oldLength: 0, newLength: 1, marked: false))
        XCTAssertFalse(g.startsGroup(location: 2, oldLength: 0, newLength: 1, marked: false))
        XCTAssertTrue(g.startsGroup(location: 9, oldLength: 0, newLength: 1, marked: false))
    }

    func testCaretMoveBreaksGroup() {
        var g = UndoGrouper()
        _ = g.startsGroup(location: 0, oldLength: 0, newLength: 1, marked: false)
        g.selectionChanged(NSRange(location: 1, length: 0))
        XCTAssertFalse(g.startsGroup(location: 1, oldLength: 0, newLength: 1, marked: false))
        g.selectionChanged(NSRange(location: 0, length: 0))
        XCTAssertTrue(g.startsGroup(location: 0, oldLength: 0, newLength: 1, marked: false))
    }

    func testDeleteRunsGroupBackwardAndForward() {
        var g = UndoGrouper()
        XCTAssertTrue(g.startsGroup(location: 4, oldLength: 1, newLength: 0, marked: false))
        XCTAssertFalse(g.startsGroup(location: 3, oldLength: 1, newLength: 0, marked: false))
        XCTAssertFalse(g.startsGroup(location: 2, oldLength: 1, newLength: 0, marked: false))
        var f = UndoGrouper()
        XCTAssertTrue(f.startsGroup(location: 2, oldLength: 1, newLength: 0, marked: false))
        XCTAssertFalse(f.startsGroup(location: 2, oldLength: 1, newLength: 0, marked: false))
    }

    func testInsertAfterDeleteAndPasteAndReplaceStartGroups() {
        var g = UndoGrouper()
        _ = g.startsGroup(location: 0, oldLength: 0, newLength: 1, marked: false)
        XCTAssertTrue(g.startsGroup(location: 0, oldLength: 1, newLength: 0, marked: false))
        XCTAssertTrue(g.startsGroup(location: 0, oldLength: 0, newLength: 5, marked: false))
        XCTAssertTrue(g.startsGroup(location: 5, oldLength: 0, newLength: 1, marked: false))
        XCTAssertTrue(g.startsGroup(location: 6, oldLength: 2, newLength: 1, marked: false))
    }

    func testCompositionIsOneGroup() {
        var g = UndoGrouper()
        XCTAssertTrue(g.startsGroup(location: 0, oldLength: 0, newLength: 1, marked: true))
        XCTAssertFalse(g.startsGroup(location: 0, oldLength: 1, newLength: 2, marked: true))
        XCTAssertFalse(g.startsGroup(location: 0, oldLength: 2, newLength: 1, marked: true))
        g.endComposition()
        XCTAssertTrue(g.startsGroup(location: 1, oldLength: 0, newLength: 1, marked: false))
    }

    func testMaxGroups() {
        XCTAssertEqual(UndoGrouper.maxGroups, 500)
    }

    func testHighlightWindowAlignsToLines() {
        let t = (0..<100).map { "line \($0)" }.joined(separator: "\n") as NSString
        let w = HighlightWindow.range(visible: NSRange(location: 300, length: 50), in: t, padding: 20)
        XCTAssertEqual(t.substring(with: NSRange(location: w.location, length: 1)), "l")
        XCTAssertTrue(NSMaxRange(w) == t.length || t.character(at: NSMaxRange(w) - 1) == 10)
        XCTAssertTrue(HighlightWindow.covers(w, NSRange(location: 300, length: 50)))
        XCTAssertFalse(HighlightWindow.covers(w, NSRange(location: 0, length: 50)))
        XCTAssertEqual(HighlightWindow.range(visible: NSRange(location: 0, length: 0), in: "" as NSString), NSRange(location: 0, length: 0))
    }

    func testShiftedRange() {
        let r = NSRange(location: 10, length: 10)
        XCTAssertEqual(HighlightWindow.shifted(r, editedAt: 2, delta: 3), NSRange(location: 13, length: 10))
        XCTAssertEqual(HighlightWindow.shifted(r, editedAt: 15, delta: 2), NSRange(location: 10, length: 12))
        XCTAssertEqual(HighlightWindow.shifted(r, editedAt: 30, delta: 2), r)
    }

    func testLineIndex() {
        let ix = LineIndex("ab\ncd\n\nxyz" as NSString)
        XCTAssertEqual(ix.starts, [0, 3, 6, 7])
        XCTAssertEqual(ix.count, 4)
        XCTAssertEqual(ix.line(at: 0), 0)
        XCTAssertEqual(ix.line(at: 4), 1)
        XCTAssertEqual(ix.line(at: 6), 2)
        XCTAssertEqual(ix.line(at: 9), 3)
        XCTAssertEqual(ix.lines(in: NSRange(location: 1, length: 6)), 0..<3)
        XCTAssertEqual(ix.lines(in: NSRange(location: 0, length: 0)), 0..<1)
        XCTAssertEqual(ix.offset(ofLine: 99), 7)
        XCTAssertEqual(LineIndex("" as NSString).count, 1)
    }

    func testMinimapFits() {
        XCTAssertTrue(MinimapModel.fits(count: 10, rowHeight: 18, viewportHeight: 300))
        XCTAssertFalse(MinimapModel.fits(count: 100, rowHeight: 18, viewportHeight: 300))
        XCTAssertFalse(MinimapModel.fits(count: 1, rowHeight: 18, viewportHeight: 0))
    }
}

extension CodeEditorLogicTests {
    func testIncrementalIndexMatchesRebuild() {
        var text = "ab\ncd\n\nxyz\nlast" as NSString
        var ix = LineIndex(text)
        let edits: [(NSRange, String)] = [
            (NSRange(location: 1, length: 0), "X"),
            (NSRange(location: 2, length: 0), "\n\n"),
            (NSRange(location: 0, length: 6), ""),
            (NSRange(location: 3, length: 4), "q\nw\ne"),
            (NSRange(location: 0, length: 0), "\n"),
            (NSRange(location: 0, length: 5), "ab"),
        ]
        for (r, rep) in edits {
            let r2 = NSRange(location: min(r.location, text.length), length: min(r.length, text.length - min(r.location, text.length)))
            ix.apply(old: r2, replacement: rep as NSString)
            text = text.replacingCharacters(in: r2, with: rep) as NSString
            XCTAssertEqual(ix, LineIndex(text), "after \(rep.debugDescription)")
        }
    }
}
