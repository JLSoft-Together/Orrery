import AppKit
import SwiftTerm

public final class ImeTerminalView: TerminalView {
    public override func unmarkText() {
        var pending: String?
        if hasMarkedText() {
            let n = markedRange().length
            pending = attributedSubstring(forProposedRange: NSRange(location: 0, length: n), actualRange: nil)?.string
        }
        super.unmarkText()
        if let p = pending, !p.isEmpty {
            insertText(p, replacementRange: NSRange(location: NSNotFound, length: 0))
        }
    }

    private var focusGuard: NSKeyValueObservation?
    private var gate: SendGate?

    public func attach(_ inner: TerminalViewDelegate) {
        let g = SendGate(view: self, inner: inner)
        gate = g
        terminalDelegate = g
    }

    public func installFocusGuard() {
        focusGuard = window?.observe(\.firstResponder, options: [.old, .new]) { [weak self] _, change in
            guard let self, change.oldValue.flatMap({ $0 === self }) == true, change.newValue.flatMap({ $0 !== self }) ?? true else { return }
            if self.hasMarkedText() {
                self.unmarkText()
                self.inputContext?.discardMarkedText()
            }
        }
    }
}

public final class SendRecorder: NSObject, TerminalViewDelegate {
    public private(set) var calls: [[UInt8]] = []
    public var onSend: (([UInt8]) -> Void)?
    public var bytes: [UInt8] { calls.flatMap { $0 } }
    public var string: String { String(decoding: bytes, as: UTF8.self) }
    public func reset() { calls.removeAll() }
    public func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) {}
    public func setTerminalTitle(source: TerminalView, title: String) {}
    public func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    public func send(source: TerminalView, data: ArraySlice<UInt8>) {
        calls.append(Array(data))
        onSend?(Array(data))
    }
    public func scrolled(source: TerminalView, position: Double) {}
    public func requestOpenLink(source: TerminalView, request: TerminalLinkRequest) {}
    public func clipboardCopy(source: TerminalView, content: Data) {}
    public func rangeChanged(source: TerminalView, startY: Int, endY: Int) {}
}

final class SendGate: NSObject, TerminalViewDelegate {
    weak var view: ImeTerminalView?
    let inner: TerminalViewDelegate
    init(view: ImeTerminalView, inner: TerminalViewDelegate) { self.view = view; self.inner = inner }
    func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) { inner.sizeChanged(source: source, newCols: newCols, newRows: newRows) }
    func setTerminalTitle(source: TerminalView, title: String) { inner.setTerminalTitle(source: source, title: title) }
    func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) { inner.hostCurrentDirectoryUpdate(source: source, directory: directory) }
    func send(source: TerminalView, data: ArraySlice<UInt8>) {
        if data.first == 13, let v = view, v.hasMarkedText() {
            v.unmarkText()
            v.send(data: data)
            return
        }
        inner.send(source: source, data: data)
    }
    func scrolled(source: TerminalView, position: Double) { inner.scrolled(source: source, position: position) }
    func requestOpenLink(source: TerminalView, request: TerminalLinkRequest) { inner.requestOpenLink(source: source, request: request) }
    func clipboardCopy(source: TerminalView, content: Data) { inner.clipboardCopy(source: source, content: content) }
    func rangeChanged(source: TerminalView, startY: Int, endY: Int) { inner.rangeChanged(source: source, startY: startY, endY: endY) }
}
