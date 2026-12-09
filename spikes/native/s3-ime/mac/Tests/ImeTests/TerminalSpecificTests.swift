import AppKit
import SwiftTerm
import XCTest
@testable import ImeKit

@MainActor
final class TerminalSpecificTests: XCTestCase {
    let none = ImeReplay.none

    func keyDown(_ code: UInt16, _ chars: String, window: NSWindow) -> NSEvent {
        NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: window.windowNumber, context: nil, characters: chars, charactersIgnoringModifiers: chars, isARepeat: false, keyCode: code)!
    }

    func testStockSwiftTermDropsMarkedTextOnUnmark() {
        let rig = Rig()
        rig.focusStock()
        rig.stock.setMarkedText("việt", selectedRange: NSRange(location: 4, length: 0), replacementRange: none)
        XCTAssertTrue(rig.stock.hasMarkedText())
        rig.stock.unmarkText()
        XCTAssertFalse(rig.stock.hasMarkedText())
        XCTAssertEqual(rig.stockRec.string, "", "SwiftTerm 1.2 stock: unmarkText discards the preedit, nothing reaches the PTY")
    }

    func testPatchedUnmarkCommitsPreedit() {
        let rig = Rig()
        rig.focusTerm()
        rig.term.setMarkedText("việt", selectedRange: NSRange(location: 4, length: 0), replacementRange: none)
        rig.term.unmarkText()
        XCTAssertFalse(rig.term.hasMarkedText())
        XCTAssertEqual(rig.rec.string, "việt")
    }

    func testStockBlurLeavesPreeditHanging() {
        let rig = Rig()
        rig.focusStock()
        rig.stock.setMarkedText("việt", selectedRange: NSRange(location: 4, length: 0), replacementRange: none)
        rig.window.makeFirstResponder(rig.other)
        XCTAssertTrue(rig.stock.hasMarkedText(), "SwiftTerm 1.2 stock: blur keeps marked state and overlay")
        XCTAssertEqual(rig.stockRec.string, "")
    }

    func testFocusGuardCommitsOnBlurAndSecondBlurIsNoop() {
        let rig = Rig()
        rig.focusTerm()
        rig.term.setMarkedText("việt", selectedRange: NSRange(location: 4, length: 0), replacementRange: none)
        rig.window.makeFirstResponder(rig.other)
        XCTAssertFalse(rig.term.hasMarkedText())
        XCTAssertEqual(rig.rec.string, "việt")
        rig.window.makeFirstResponder(rig.term)
        rig.window.makeFirstResponder(rig.other)
        XCTAssertEqual(rig.rec.string, "việt")
    }

    func testMarkedStateTransitions() {
        let rig = Rig()
        rig.focusTerm()
        let t = rig.term
        XCTAssertFalse(t.hasMarkedText())
        t.setMarkedText("v", selectedRange: NSRange(location: 1, length: 0), replacementRange: none)
        t.setMarkedText(NSAttributedString(string: "vi"), selectedRange: NSRange(location: 2, length: 0), replacementRange: none)
        XCTAssertTrue(t.hasMarkedText())
        XCTAssertEqual(t.markedRange(), NSRange(location: 0, length: 2))
        XCTAssertEqual(rig.rec.bytes.count, 0)
        t.setMarkedText("", selectedRange: NSRange(location: 0, length: 0), replacementRange: none)
        XCTAssertFalse(t.hasMarkedText())
        XCTAssertEqual(rig.rec.bytes.count, 0)
        t.setMarkedText("vi", selectedRange: NSRange(location: 2, length: 0), replacementRange: none)
        t.insertText("vị", replacementRange: none)
        XCTAssertFalse(t.hasMarkedText())
        XCTAssertEqual(rig.rec.string, "vị")
    }

    func testFirstRectNearCaretWhileComposing() {
        let rig = Rig()
        rig.focusTerm()
        rig.term.setMarkedText("việt", selectedRange: NSRange(location: 4, length: 0), replacementRange: none)
        let r = rig.term.firstRect(forCharacterRange: NSRange(location: 0, length: 4), actualRange: nil)
        XCTAssertGreaterThan(r.height, 0)
        XCTAssertGreaterThan(r.width, 0)
    }

    func testEnterKeyWhileComposingCommitsPreeditBeforeCR() {
        let rig = Rig()
        rig.focusTerm()
        rig.term.setMarkedText("xin", selectedRange: NSRange(location: 3, length: 0), replacementRange: none)
        rig.term.keyDown(with: keyDown(36, "\r", window: rig.window))
        XCTAssertEqual(rig.rec.calls, [Array("xin".utf8), [13]], "preedit must be committed before CR")
        XCTAssertFalse(rig.term.hasMarkedText())
    }

    func testEnterKeyWithoutCompositionSendsCR() {
        let rig = Rig()
        rig.focusTerm()
        rig.term.keyDown(with: keyDown(36, "\r", window: rig.window))
        XCTAssertEqual(rig.rec.bytes, [13])
    }

    func testTypingWhileStreamingKeepsOrderAndUtf8Atomic() {
        let rig = Rig()
        rig.focusTerm()
        let mode = VietMode.telex
        let keys = ImeSession.tokens(of: (VietCorpus.sentence + " ") + (VietCorpus.sentence + " "), mode: mode)
        let steps = ImeSession.steps(for: keys, mode: mode)
        var n = 0
        let chunk = Array((String(repeating: "stream output line \u{1b}[32mok\u{1b}[0m \u{1b}[6n\r\n", count: 8)).utf8)
        ImeReplay.play(steps, on: rig.term, afterStep: { _ in
            n += 1
            rig.term.feed(byteArray: chunk[...])
        })
        rig.pump(0.1)
        let replies = rig.rec.calls.filter { $0.first == 0x1b }
        let typed = rig.rec.calls.filter { $0.first != 0x1b }
        XCTAssertEqual(nfc(String(decoding: typed.flatMap { $0 }, as: UTF8.self)), nfc(String(repeating: VietCorpus.sentence + " ", count: 2)))
        XCTAssertFalse(replies.isEmpty)
        for c in typed { XCTAssertNotNil(String(validatingUTF8: c.map { CChar(bitPattern: $0) } + [0]), "each send() call must be whole UTF-8") }
        XCTAssertGreaterThan(n, 100)
    }

    func testTenCharsPerSecondRealTimeWhileStreaming() {
        let rig = Rig()
        rig.focusTerm()
        let steps = ImeSession.steps(for: ImeSession.tokens(of: "Tiếng Việt có dấu ", mode: .telex), mode: .telex)
        let chunk = Array(String(repeating: "x", count: 4000).utf8)
        let t0 = Date()
        ImeReplay.play(steps, on: rig.term, afterStep: { _ in
            rig.term.feed(byteArray: chunk[...])
            rig.pump(0.1)
        })
        let elapsed = Date().timeIntervalSince(t0)
        XCTAssertEqual(nfc(rig.rec.string), nfc("Tiếng Việt có dấu "))
        print("S3 stream 10 steps/s: \(steps.count) steps in \(String(format: "%.2f", elapsed)) s")
    }
}
