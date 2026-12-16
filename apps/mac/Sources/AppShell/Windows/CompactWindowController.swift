import AppKit

@MainActor
final class CompactWindowController: NSObject, NSWindowDelegate {
    private(set) var window: NSWindow?
    private let make: @MainActor () -> NSView
    private let style: @MainActor () -> (NSColor, NSAppearance?)
    private let title: @MainActor () -> String
    var onClose: () -> Void = {}

    init(make: @escaping @MainActor () -> NSView, style: @escaping @MainActor () -> (NSColor, NSAppearance?), title: @escaping @MainActor () -> String) {
        self.make = make
        self.style = style
        self.title = title
    }

    var isOpen: Bool { window != nil }

    func show() {
        let w = window ?? build()
        window = w
        retitle()
        w.makeKeyAndOrderFront(nil)
    }

    func close() {
        window?.close()
    }

    func retheme() {
        guard let w = window else { return }
        let (bg, appearance) = style()
        w.backgroundColor = bg
        w.appearance = appearance
    }

    func retitle() {
        window?.title = title()
    }

    func windowWillClose(_ notification: Notification) {
        window?.delegate = nil
        window?.contentView = nil
        window = nil
        onClose()
    }

    private func build() -> NSWindow {
        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: WindowSpec.compact),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        w.isReleasedWhenClosed = false
        w.minSize = WindowSpec.compactMin
        w.collectionBehavior.insert(.fullScreenAuxiliary)
        w.tabbingMode = .disallowed
        w.delegate = self
        let (bg, appearance) = style()
        w.backgroundColor = bg
        w.appearance = appearance
        w.contentView = make()
        w.center()
        return w
    }
}
