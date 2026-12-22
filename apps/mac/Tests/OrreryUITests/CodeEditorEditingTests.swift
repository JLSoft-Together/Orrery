import XCTest
import AppKit
import OrreryBridge
@testable import OrreryUI

@MainActor
final class CodeEditorEditingTests: XCTestCase {
    private func make(_ text: String) -> (CodeEditorModel, NSWindow) {
        let m = CodeEditorModel()
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 600, height: 300), styleMask: [.titled], backing: .buffered, defer: true)
        window.isReleasedWhenClosed = false
        m.core.scroll.frame = CGRect(x: 0, y: 0, width: 600, height: 300)
        window.contentView?.addSubview(m.core.scroll)
        m.core.apply(palette: CodeEditorTests.dark)
        m.setText(text, path: "a.txt")
        m.core.scroll.layoutSubtreeIfNeeded()
        return (m, window)
    }

    private func lines(_ n: Int, _ prefix: String = "line") -> String { (0..<n).map { "\(prefix) \($0)" }.joined(separator: "\n") }

    func testReloadKeepsLineColumnAndScroll() {
        let (m, _) = make(lines(400))
        m.seek(line: 200)
        let y = m.core.scroll.contentView.bounds.minY
        XCTAssertGreaterThan(y, 0)
        m.setCaret(m.core.index.offset(ofLine: 205) + 3)
        m.reload(lines(400, "LINE"))
        XCTAssertEqual(m.caretLine, 205)
        XCTAssertEqual(m.caret, m.core.index.offset(ofLine: 205) + 3)
        XCTAssertEqual(m.core.scroll.contentView.bounds.minY, y, accuracy: 1)
        m.reload("ab\n👍")
        XCTAssertEqual(m.caretLine, 1)
        XCTAssertLessThanOrEqual(m.caret, (m.text as NSString).length)
        m.reload("")
        XCTAssertEqual(m.caret, 0)
    }

    func testReloadIsNotAnEditButUndoIs() {
        let (m, _) = make("a")
        var edits = 0
        m.onChange = { edits += 1 }
        m.reload("b")
        XCTAssertEqual(edits, 0)
        m.core.textView.insertText("x", replacementRange: NSRange(location: 0, length: 0))
        XCTAssertEqual(edits, 1)
        m.core.textView.undo(nil)
        XCTAssertEqual(edits, 2)
        m.core.textView.redo(nil)
        XCTAssertEqual(edits, 3)
    }

    func testLineNumbersFollowTheText() {
        let (m, _) = make("a\nb\nc")
        let rows = m.core.lineRows()
        XCTAssertEqual(rows.map(\.line), [0, 1, 2])
        XCTAssertEqual(rows.map(\.y), rows.map(\.y).sorted())
        XCTAssertTrue(make("").0.core.lineRows().count <= 1)
        XCTAssertGreaterThan(EditorGutterView.width(lines: 100_000), EditorGutterView.width(lines: 10))
        m.core.textView.insertText("\n", replacementRange: NSRange(location: 5, length: 0))
        XCTAssertEqual(m.core.lineRows().map(\.line), [0, 1, 2, 3])
    }

    func testWrapHasNoSidewaysScroll() {
        let (m, _) = make(String(repeating: "word ", count: 100) + "\nend")
        XCTAssertTrue(m.core.scroll.hasHorizontalScroller)
        m.core.setWrap(true)
        m.core.scroll.layoutSubtreeIfNeeded()
        XCTAssertFalse(m.core.scroll.hasHorizontalScroller)
        XCTAssertLessThanOrEqual(m.core.textView.frame.width, m.core.scroll.contentSize.width + 1)
        XCTAssertGreaterThan(m.core.lineRows().last?.y ?? 0, 60)
        m.core.setWrap(false)
        XCTAssertTrue(m.core.scroll.hasHorizontalScroller)
    }

    func testSaveKeyAndBlurReachTheModelOnlyWithFocus() throws {
        let (m, window) = make("a")
        var saves = 0
        var blurs = 0
        m.onSave = { saves += 1 }
        m.onBlur = { blurs += 1 }
        let key = try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: .command, timestamp: 0, windowNumber: window.windowNumber, context: nil,
            characters: "s", charactersIgnoringModifiers: "s", isARepeat: false, keyCode: 1
        ))
        XCTAssertFalse(m.core.textView.performKeyEquivalent(with: key))
        m.focus()
        XCTAssertTrue(window.firstResponder === m.core.textView)
        XCTAssertTrue(m.core.textView.performKeyEquivalent(with: key))
        XCTAssertEqual(saves, 1)
        window.makeFirstResponder(nil)
        XCTAssertEqual(blurs, 1)
        m.focus()
        m.core.scroll.removeFromSuperview()
        XCTAssertEqual(blurs, 2)
        var resigned = 0
        m.onWindowResign = { resigned += 1 }
        NotificationCenter.default.post(name: NSWindow.didResignKeyNotification, object: window)
        XCTAssertEqual(resigned, 1)
    }

    func testFocusAskedBeforeMountingIsGivenLater() async {
        let m = CodeEditorModel()
        m.focus()
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 100, height: 100), styleMask: [.titled], backing: .buffered, defer: true)
        window.isReleasedWhenClosed = false
        window.contentView?.addSubview(m.core.scroll)
        try? await Task.sleep(for: .milliseconds(50))
        XCTAssertTrue(window.firstResponder === m.core.textView)
    }

    func testFindRangesIgnoreCaseAndStopAtTheMax() {
        let (m, _) = make("Ab ab AB")
        XCTAssertEqual(m.ranges(of: "ab", max: 10).map(\.location), [0, 3, 6])
        XCTAssertEqual(m.ranges(of: "ab", max: 2).count, 2)
        XCTAssertEqual(m.ranges(of: "", max: 2), [])
        m.reveal(NSRange(location: 6, length: 2))
        XCTAssertEqual(m.core.textView.selectedRange(), NSRange(location: 6, length: 2))
    }
}
