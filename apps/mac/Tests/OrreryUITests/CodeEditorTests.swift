import XCTest
import AppKit
import OrreryBridge
@testable import OrreryUI

@MainActor
final class CodeEditorTests: XCTestCase {
    static let dark = ThemeStore(defaults: UserDefaults(suiteName: "editor-\(UUID().uuidString)")!, override: ThemeId.orreryDark.rawValue, osReducedMotion: true).palette

    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func make(_ text: String = "", path: String? = "a.rs", palette: Palette = CodeEditorTests.dark) -> EditorCore {
        let core = EditorCore()
        core.scroll.frame = CGRect(x: 0, y: 0, width: 600, height: 400)
        core.apply(palette: palette)
        core.setText(text, path: path)
        core.scroll.layoutSubtreeIfNeeded()
        return core
    }

    private func type(_ core: EditorCore, _ s: String) {
        for ch in s {
            core.textView.insertText(String(ch), replacementRange: core.textView.selectedRange())
        }
    }

    func testTypingThenUndoIsOneStep() {
        let c = make()
        type(c, "abc")
        XCTAssertEqual(c.textView.string, "abc")
        c.textView.undo(nil)
        XCTAssertEqual(c.textView.string, "")
        c.textView.redo(nil)
        XCTAssertEqual(c.textView.string, "abc")
    }

    func testCaretMoveSplitsUndoGroups() {
        let c = make()
        type(c, "abc")
        c.textView.setSelectedRange(NSRange(location: 0, length: 0))
        type(c, "xy")
        XCTAssertEqual(c.textView.string, "xyabc")
        c.textView.undo(nil)
        XCTAssertEqual(c.textView.string, "abc")
        c.textView.undo(nil)
        XCTAssertEqual(c.textView.string, "")
    }

    func testBackspaceRunIsOneStep() {
        let c = make("hello")
        c.textView.setSelectedRange(NSRange(location: 5, length: 0))
        c.textView.deleteBackward(nil)
        c.textView.deleteBackward(nil)
        c.textView.deleteBackward(nil)
        XCTAssertEqual(c.textView.string, "he")
        c.textView.undo(nil)
        XCTAssertEqual(c.textView.string, "hello")
    }

    func testEnterKeepsIndentAndTabInsertsFourSpaces() {
        let c = make("    a")
        c.textView.setSelectedRange(NSRange(location: 5, length: 0))
        c.textView.insertNewline(nil)
        XCTAssertEqual(c.textView.string, "    a\n    ")
        c.textView.insertTab(nil)
        XCTAssertEqual(c.textView.string, "    a\n        ")
    }

    func testSmartHome() {
        let c = make("    body")
        c.textView.setSelectedRange(NSRange(location: 8, length: 0))
        c.textView.moveToBeginningOfLine(nil)
        XCTAssertEqual(c.textView.selectedRange().location, 4)
        c.textView.moveToBeginningOfLine(nil)
        XCTAssertEqual(c.textView.selectedRange().location, 0)
    }

    func testSetTextClearsHistoryAndReportsState() {
        let c = make()
        type(c, "abc")
        c.setText("x\ny\nz", path: "a.rs")
        XCTAssertFalse(c.textView.history.canUndo)
        XCTAssertEqual(c.index.count, 3)
        XCTAssertEqual(c.snapshot().lineCount, 3)
        XCTAssertEqual(c.textView.history.levelsOfUndo, 500)
    }

    func testIncrementalHighlightMatchesFreshParse() {
        let src = "fn main() {\n    let n = 42;\n}\n"
        let c = make(src)
        c.textView.setSelectedRange(NSRange(location: 16, length: 0))
        type(c, "mut ")
        let now = c.textView.string
        let fresh = IncrementalHighlighter(lang: "rs")
        fresh.setText(now)
        let want = fresh.highlight(NSRange(location: 0, length: (now as NSString).length))
        let layout = c.textView.layoutManager!
        let kw = CodeSyntax.color(.keyword, CodeEditorTests.dark.syntax).nsColor
        for s in want where s.scope == .keyword {
            let attr = layout.temporaryAttribute(.foregroundColor, atCharacterIndex: s.start, effectiveRange: nil) as? NSColor
            XCTAssertEqual(attr, kw, "keyword at \(s.start)")
        }
        XCTAssertTrue(want.contains { s in s.scope == .keyword && (now as NSString).substring(with: NSRange(location: s.start, length: s.end - s.start)) == "let" })
    }

    func testLimitedTextIsPlain() {
        let c = make(String(repeating: "a", count: 400_001))
        XCTAssertTrue(c.limited)
        XCTAssertTrue(c.snapshot().limited)
        let attr = c.textView.layoutManager!.temporaryAttribute(.foregroundColor, atCharacterIndex: 0, effectiveRange: nil)
        XCTAssertNil(attr)
    }

    func testUnknownLanguageIsPlainWithoutNotice() {
        let c = make("hello", path: "a.unknown")
        XCTAssertFalse(c.limited)
    }

    func testModelAPI() {
        let m = CodeEditorModel()
        m.setText("one\ntwo\nthree", path: "a.txt")
        XCTAssertEqual(m.text, "one\ntwo\nthree")
        m.setCaret(5)
        XCTAssertEqual(m.caret, 5)
        XCTAssertEqual(m.core.snapshot().caretLine, 1)
        m.setCaret(999)
        XCTAssertEqual(m.caret, 13)
    }

    func testChangedEventFires() {
        let m = CodeEditorModel()
        m.setText("", path: "a.rs")
        var n = 0
        m.onChange = { n += 1 }
        m.core.textView.insertText("a", replacementRange: m.core.textView.selectedRange())
        XCTAssertEqual(n, 1)
    }

    func testSeekScrollsToLine() {
        let c = make((0..<500).map { "line \($0)" }.joined(separator: "\n"), path: nil)
        c.seek(line: 200)
        let vis = c.snapshot().visible
        XCTAssertTrue(vis.contains(200), "\(vis)")
        XCTAssertLessThan(vis.count, 500)
    }

    func testEditorStringsExist() {
        L.language = .vi
        XCTAssertNotEqual(L.s("code.editor"), "code.editor")
        L.language = .en
        XCTAssertEqual(L.s("code.editor"), "Code editor")
    }

    func testS7TimingTwentyThousandLines() {
        let src = (0..<20_000).map { "let a = \($0);" }.joined(separator: "\n")
        let clock = ContinuousClock()
        let core = EditorCore()
        core.scroll.frame = CGRect(x: 0, y: 0, width: 800, height: 500)
        core.apply(palette: CodeEditorTests.dark)
        let open = clock.measure {
            core.setText(src, path: "a.rs")
            core.scroll.layoutSubtreeIfNeeded()
        }
        let mid = (src as NSString).length / 2
        core.textView.setSelectedRange(NSRange(location: mid, length: 0))
        core.seek(line: 10_000)
        var samples: [Double] = []
        for _ in 0..<20 {
            let d = clock.measure {
                core.textView.insertText("x", replacementRange: core.textView.selectedRange())
                core.scroll.layoutSubtreeIfNeeded()
            }
            samples.append(Double(d.components.attoseconds) / 1e15 + Double(d.components.seconds) * 1000)
        }
        let openMs = Double(open.components.attoseconds) / 1e15 + Double(open.components.seconds) * 1000
        let avg = samples.reduce(0, +) / Double(samples.count)
        print("S7_MAC open_ms=\(openMs) type_avg_ms=\(avg) type_worst_ms=\(samples.max() ?? 0) bytes=\(src.utf8.count)")
        guard ProcessInfo.processInfo.environment["ORRERY_PERF"] == "1" else { return }
        XCTAssertLessThan(openMs, 300)
        XCTAssertLessThan(avg, 100)
    }
}
