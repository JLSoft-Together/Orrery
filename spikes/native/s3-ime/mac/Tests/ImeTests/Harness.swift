import AppKit
import SwiftTerm
import XCTest
@testable import ImeKit

@MainActor
final class Rig {
    let window: NSWindow
    let term: ImeTerminalView
    let stock: TerminalView
    let stockRec = SendRecorder()
    let rec = SendRecorder()
    let textView: NSTextView
    let field: NSTextField
    let other: NSView

    init() {
        _ = NSApplication.shared
        window = NSWindow(contentRect: NSRect(x: -5000, y: -5000, width: 900, height: 700), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let root = NSView(frame: NSRect(x: 0, y: 0, width: 900, height: 700))
        term = ImeTerminalView(frame: NSRect(x: 0, y: 400, width: 600, height: 280))
        stock = TerminalView(frame: NSRect(x: 0, y: 120, width: 600, height: 270))
        term.attach(rec)
        stock.terminalDelegate = stockRec
        textView = NSTextView(usingTextLayoutManager: true)
        textView.frame = NSRect(x: 620, y: 400, width: 270, height: 280)
        textView.isRichText = false
        field = NSTextField(frame: NSRect(x: 620, y: 300, width: 270, height: 24))
        other = NSView(frame: NSRect(x: 620, y: 200, width: 100, height: 40))
        other.focusRingType = .none
        for v in [term, stock, textView, field, other] as [NSView] { root.addSubview(v) }
        window.contentView = root
        window.orderBack(nil)
        term.installFocusGuard()
    }

    func focusTerm() { window.makeFirstResponder(term) }
    func focusStock() { window.makeFirstResponder(stock) }
    func focusTextView() { window.makeFirstResponder(textView) }
    func focusField() -> NSTextInputClient {
        window.makeFirstResponder(field)
        return field.currentEditor() as! NSTextInputClient
    }
    func blur() { window.makeFirstResponder(window.contentView) }
    func reset() { rec.reset(); stockRec.reset(); textView.string = ""; field.stringValue = "" }
    func pump(_ s: Double = 0.01) { RunLoop.current.run(until: Date().addingTimeInterval(s)) }
}

func nfc(_ s: String) -> String { s.precomposedStringWithCanonicalMapping }
