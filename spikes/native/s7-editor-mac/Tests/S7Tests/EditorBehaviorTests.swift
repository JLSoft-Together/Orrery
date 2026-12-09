import AppKit
import XCTest
@testable import EditorKit

@MainActor
final class EditorBehaviorTests: XCTestCase {
    private let none = NSRange(location: NSNotFound, length: 0)

    private func assertInSync(_ e: EditorView, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(e.engine.snapshotString(), e.textView.string, file: file, line: line)
    }

    func testEnginesStaysInSyncWhileTyping() {
        let (e, w) = Harness.makeEditor(text: SampleCode.generate(lines: 500))
        Harness.settle(e, w)
        e.textView.setSelectedRange(NSRange(location: 1200, length: 0))
        for ch in ["a", "b", "\n", "c", "/*", "x"] { e.textView.insertText(ch, replacementRange: none) }
        assertInSync(e)
        e.textView.deleteBackward(nil)
        e.textView.deleteBackward(nil)
        assertInSync(e)
    }

    func testTelexSimulationNoLostOrDuplicatedCharacters() {
        let (e, w) = Harness.makeEditor(text: "")
        let tv = e.textView
        let steps = ["v", "vi", "vie", "viê", "việ"]
        for s in steps { tv.setMarkedText(s, selectedRange: NSRange(location: s.utf16.count, length: 0), replacementRange: none) }
        XCTAssertTrue(tv.hasMarkedText())
        tv.insertText("việt", replacementRange: none)
        XCTAssertFalse(tv.hasMarkedText())
        tv.insertText(" ", replacementRange: none)
        for s in ["n", "na", "nam"] { tv.setMarkedText(s, selectedRange: NSRange(location: s.utf16.count, length: 0), replacementRange: none) }
        tv.insertText("nam", replacementRange: none)
        XCTAssertEqual(tv.string, "việt nam")
        assertInSync(e)
        _ = w
    }

    func testVniSimulationWithToneReplace() {
        let (e, _) = Harness.makeEditor(text: "")
        let tv = e.textView
        for s in ["t", "to", "toa", "toá", "toán"] {
            tv.setMarkedText(s, selectedRange: NSRange(location: s.utf16.count, length: 0), replacementRange: none)
        }
        tv.insertText("toán", replacementRange: none)
        XCTAssertEqual(tv.string, "toán")
        assertInSync(e)
    }

    func testMarkedTextMidDocumentKeepsEngineInSync() {
        let (e, _) = Harness.makeEditor(text: "const a = 1\nconst b = 2\n")
        let tv = e.textView
        tv.setSelectedRange(NSRange(location: 11, length: 0))
        for s in ["x", "xa", "xá"] { tv.setMarkedText(s, selectedRange: NSRange(location: s.utf16.count, length: 0), replacementRange: none) }
        tv.insertText("xá", replacementRange: none)
        XCTAssertEqual(tv.string, "const a = 1xá\nconst b = 2\n")
        assertInSync(e)
    }

    func testUndoRedo500Steps() {
        let (e, _) = Harness.makeEditor(text: "start\n")
        let tv = e.textView
        let um = tv.undoManager!
        tv.setSelectedRange(NSRange(location: 0, length: 0))
        for i in 0..<500 {
            um.beginUndoGrouping()
            tv.insertText("\(i % 10)", replacementRange: none)
            um.endUndoGrouping()
        }
        XCTAssertEqual(tv.string.count, 506)
        for _ in 0..<500 { um.undo() }
        XCTAssertEqual(tv.string, "start\n")
        assertInSync(e)
        for _ in 0..<500 { um.redo() }
        XCTAssertEqual(tv.string.count, 506)
        assertInSync(e)
    }

    func testRegexFindReplaceSingleUndo() throws {
        let (e, _) = Harness.makeEditor(text: "foo1 bar foo22 baz foo333\nfoo4\n")
        let found = try e.findAll(pattern: "foo(\\d+)")
        XCTAssertEqual(found.count, 4)
        let n = try e.replaceAll(pattern: "foo(\\d+)", template: "n$1")
        XCTAssertEqual(n, 4)
        XCTAssertEqual(e.textView.string, "n1 bar n22 baz n333\nn4\n")
        assertInSync(e)
        e.textView.undoManager?.undo()
        XCTAssertEqual(e.textView.string, "foo1 bar foo22 baz foo333\nfoo4\n")
        assertInSync(e)
    }

    func testNativeNSTextViewKeepsOnlyOneSelection() {
        let (e, _) = Harness.makeEditor(text: "a\nb\nc\n")
        let tv = e.textView
        tv.setSelectedRanges(
            [NSValue(range: NSRange(location: 1, length: 0)), NSValue(range: NSRange(location: 3, length: 0))],
            affinity: .downstream, stillSelecting: false)
        XCTAssertEqual(tv.selectedRanges.count, 1)
    }

    func testMultiCursorTypeBackspaceAndUndo() {
        let (e, _) = Harness.makeEditor(text: "a\nb\nc\n")
        e.cursors.set([NSRange(location: 1, length: 0), NSRange(location: 3, length: 0), NSRange(location: 5, length: 0)])
        e.typeAtCursors("X")
        XCTAssertEqual(e.textView.string, "aX\nbX\ncX\n")
        assertInSync(e)
        XCTAssertEqual(e.cursors.ranges.map(\.location), [2, 5, 8])
        e.typeAtCursors("YY")
        XCTAssertEqual(e.textView.string, "aXYY\nbXYY\ncXYY\n")
        e.backspaceAtCursors()
        XCTAssertEqual(e.textView.string, "aXY\nbXY\ncXY\n")
        assertInSync(e)
        e.textView.undoManager?.undo()
        e.textView.undoManager?.undo()
        e.textView.undoManager?.undo()
        XCTAssertEqual(e.textView.string, "a\nb\nc\n")
        assertInSync(e)
    }

    func testMultiCursorWithSelectionsReplaces() {
        let (e, _) = Harness.makeEditor(text: "foo bar foo\n")
        e.cursors.set([NSRange(location: 0, length: 3), NSRange(location: 8, length: 3)])
        e.typeAtCursors("z")
        XCTAssertEqual(e.textView.string, "z bar z\n")
        XCTAssertEqual(e.cursors.ranges.map(\.location), [1, 7])
    }

    func testHighlightAppliedToViewportAsync() {
        let (e, w) = Harness.makeEditor(text: SampleCode.generate(lines: 3000))
        Harness.settle(e, w)
        var applied = false
        e.onHighlightApplied = { applied = true }
        e.highlightVisible(sync: false)
        XCTAssertTrue(Harness.waitUntil { applied })
        let tlm = e.layoutManager
        var colored = 0
        let doc = e.contentStorage.documentRange
        let end = e.contentStorage.location(doc.location, offsetBy: 400)!
        tlm.enumerateRenderingAttributes(from: doc.location, reverse: false) { _, attrs, r in
            if attrs[.foregroundColor] != nil { colored += 1 }
            return tlm.offset(from: doc.location, to: r.location) < 400 && r.endLocation.compare(end) != .orderedDescending
        }
        XCTAssertGreaterThan(colored, 0)
    }

    func testGutterDrawsLinesAfterScroll() {
        let (e, w) = Harness.makeEditor(text: SampleCode.generate(lines: 3000))
        Harness.settle(e, w)
        e.scrollTo(line: 2000)
        Harness.settle(e, w)
        e.scrollView.verticalRulerView?.display()
        XCTAssertGreaterThan(e.lastGutterLines, 20)
    }

    func testBookmarkAndDiffMarkersFollowEdits() {
        let (e, w) = Harness.makeEditor(text: "a\nb\nc\nd\n")
        e.toggleBookmark(line: 2)
        e.textView.setSelectedRange(NSRange(location: 0, length: 0))
        e.textView.insertText("new\nlines\n", replacementRange: none)
        XCTAssertTrue(e.markers.bookmarks.contains(4))
        XCTAssertEqual(e.markers.diff[0], .modified)
        XCTAssertEqual(e.markers.diff[1], .added)
        Harness.settle(e, w)
        e.scrollView.verticalRulerView?.display()
        XCTAssertGreaterThan(e.lastGutterLines, 0)
    }
}
