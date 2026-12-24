import SwiftUI
import AppKit
import SwiftTerm
import OrreryUI

public struct TerminalPaneView: NSViewRepresentable {
    let registry: TerminalRegistry
    let tabId: String
    let cwd: String?
    let command: String?
    let palette: Palette
    let processId: Int?
    let focused: Bool
    let generation: Int
    @Environment(ThemeStore.self) private var theme: ThemeStore?

    public init(registry: TerminalRegistry, tabId: String, cwd: String?, command: String? = nil, processId: Int? = nil, palette: Palette, focused: Bool, generation: Int = 0) {
        self.generation = generation
        self.processId = processId
        self.command = command
        self.registry = registry
        self.tabId = tabId
        self.cwd = cwd
        self.palette = palette
        self.focused = focused
    }

    public func makeNSView(context: Context) -> TerminalHostView {
        let host = TerminalHostView()
        host.wantsLayer = true
        return host
    }

    public func updateNSView(_ host: TerminalHostView, context: Context) {
        host.layer?.backgroundColor = palette.well.nsColor.cgColor
        if registry.theme == nil { registry.theme = theme }
        let term = registry.view(for: tabId, cwd: cwd, command: command, processId: processId, palette: palette)
        let fresh = host.attach(term)
        let gained = focused && (fresh || !host.wasFocused)
        host.wasFocused = focused
        if gained {
            DispatchQueue.main.async { [weak host] in
                guard let host, host.window != nil else { return }
                host.window?.makeFirstResponder(term)
            }
        }
    }
}

public final class TerminalHostView: NSView {
    private weak var term: NSView?
    private let inset: CGFloat = 8
    var wasFocused = false

    @discardableResult
    func attach(_ view: NSView) -> Bool {
        guard term !== view else { return false }
        term?.removeFromSuperview()
        view.removeFromSuperview()
        view.translatesAutoresizingMaskIntoConstraints = true
        view.autoresizingMask = []
        place(view)
        addSubview(view)
        term = view
        return true
    }

    public override func layout() {
        super.layout()
        if let term { place(term) }
    }

    public override func resizeSubviews(withOldSize oldSize: NSSize) {
        super.resizeSubviews(withOldSize: oldSize)
        if let term { place(term) }
    }

    private func place(_ view: NSView) {
        let frame = bounds.insetBy(dx: inset, dy: inset / 2)
        guard !frame.isNull, frame.width > 1, frame.height > 1 else { return }
        view.frame = frame
    }

    public override var isFlipped: Bool { true }
}
