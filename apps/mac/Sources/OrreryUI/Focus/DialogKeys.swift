import AppKit
import SwiftUI

struct DialogKeyAnchor: NSViewRepresentable {
    let ring: DialogRing
    let dismiss: () -> Void

    func makeNSView(context: Context) -> DialogKeyView {
        DialogKeyView(ring: ring)
    }

    func updateNSView(_ v: DialogKeyView, context: Context) {
        v.dismiss = dismiss
    }
}

final class DialogKeyView: FocusReturnView {
    static let settle: TimeInterval = 0.1
    static let menuKeys: Set<UInt16> = [36, 76, 125]

    var dismiss: () -> Void = {}
    let ring: DialogRing
    private var token: Any?

    init(ring: DialogRing) {
        self.ring = ring
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        nil
    }

    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        if event.keyCode == 53 { dismiss() }
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let window, token == nil else { return }
        ring.window = window
        ring.activate()
        token = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            let code = event.keyCode
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask).rawValue
            let number = event.windowNumber
            let used = MainActor.assumeIsolated { self?.handle(code: code, flags: NSEvent.ModifierFlags(rawValue: flags), windowNumber: number) ?? false }
            return used ? nil : event
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.settle) { [weak self] in self?.claim() }
    }

    override func viewWillMove(toWindow newWindow: NSWindow?) {
        super.viewWillMove(toWindow: newWindow)
        guard newWindow == nil, window != nil else { return }
        release()
    }

    func handle(code: UInt16, flags: NSEvent.ModifierFlags, windowNumber: Int) -> Bool {
        guard let window, window.windowNumber == windowNumber, ring.isTop(in: window) else { return false }
        let responder = window.firstResponder
        if KeyFocus.capturing(responder) { return false }
        let mods = flags.intersection([.command, .control, .option, .shift])
        if code == 48, mods.isEmpty || mods == .shift {
            if mods.isEmpty, let tv = responder as? NSTextView, tv.isEditable, !tv.isFieldEditor { return false }
            ring.move(mods.isEmpty ? 1 : -1)
            return true
        }
        if code == 49, mods.isEmpty, !KeyFocus.editingText(responder) { return ring.press() }
        if Self.menuKeys.contains(code), mods.isEmpty, !KeyFocus.editingText(responder) { return ring.openMenu() }
        return false
    }

    private func claim() {
        guard let window, ring.isTop(in: window), !holdsDialogFocus(window) else { return }
        window.makeFirstResponder(self)
    }

    private func holdsDialogFocus(_ window: NSWindow) -> Bool {
        if ring.stops().contains(where: { $0.holdsFocus }) { return true }
        let responder = window.firstResponder
        guard let view = (responder as? NSTextView)?.delegate as? NSView ?? responder as? NSView, view.window === window else { return false }
        return convert(bounds, to: nil).insetBy(dx: -2, dy: -2).contains(view.convert(view.bounds, to: nil))
    }

    private func release() {
        if let token { NSEvent.removeMonitor(token) }
        token = nil
        ring.deactivate()
    }
}

final class DialogLayerView: NSView {
    private let ring = DialogRing()

    override func hitTest(_ point: NSPoint) -> NSView? {
        nil
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let window else { return }
        ring.window = window
        ring.activate()
    }

    override func viewWillMove(toWindow newWindow: NSWindow?) {
        super.viewWillMove(toWindow: newWindow)
        if newWindow == nil { ring.deactivate() }
    }
}

private struct DialogLayer: NSViewRepresentable {
    func makeNSView(context: Context) -> DialogLayerView {
        DialogLayerView()
    }

    func updateNSView(_ v: DialogLayerView, context: Context) {}
}

public extension View {
    func kitKeyLayer() -> some View {
        background { DialogLayer() }
    }
}
