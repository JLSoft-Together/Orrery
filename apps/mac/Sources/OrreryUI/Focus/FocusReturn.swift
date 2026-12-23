import AppKit
import SwiftUI

@MainActor
struct FocusMemory {
    private weak var previous: NSResponder?

    mutating func capture(_ window: NSWindow) {
        let responder = window.firstResponder
        let edited = (responder as? NSTextView).flatMap { $0.isFieldEditor ? $0.delegate as? NSResponder : nil }
        previous = edited ?? responder
    }

    static func fellBack(_ current: NSResponder?, from view: NSView, in window: NSWindow) -> Bool {
        if current == nil || current === window || current is FocusReturnView { return true }
        guard let held = current as? NSView else { return false }
        return held.window !== window || (held !== view && view.isDescendant(of: held))
    }

    func restore(_ window: NSWindow) {
        guard let view = previous as? NSView else { return }
        let home = ObjectIdentifier(window)
        DispatchQueue.main.async { [weak view] in
            guard let view, let window = view.window, ObjectIdentifier(window) == home else { return }
            let current = window.firstResponder
            if FocusMemory.fellBack(current, from: view, in: window) { window.makeFirstResponder(view) }
        }
    }
}

class FocusReturnView: NSView {
    private var memory = FocusMemory()

    override func hitTest(_ point: NSPoint) -> NSView? {
        nil
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if let window { memory.capture(window) }
    }

    override func viewWillMove(toWindow newWindow: NSWindow?) {
        super.viewWillMove(toWindow: newWindow)
        if newWindow == nil, let window { memory.restore(window) }
    }
}

struct FocusReturn: NSViewRepresentable {
    func makeNSView(context: Context) -> FocusReturnView {
        FocusReturnView()
    }

    func updateNSView(_ v: FocusReturnView, context: Context) {}
}

public extension View {
    func kitFocusReturn() -> some View {
        background { FocusReturn() }
    }
}
