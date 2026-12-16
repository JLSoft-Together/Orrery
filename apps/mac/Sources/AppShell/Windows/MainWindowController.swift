import AppKit

@MainActor
final class MainWindowController: NSObject, NSWindowDelegate {
    let window: NSWindow
    private let keeper: WindowBoundsKeeper
    private let onVisibility: (Bool, Bool) -> Void
    private let onChrome: () -> Void

    init(content: NSView, background: NSColor, appearance: NSAppearance?, toolbar: NSToolbar?, port: any WindowBoundsPort, onVisibility: @escaping (Bool, Bool) -> Void, onChrome: @escaping () -> Void) {
        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: WindowSpec.main),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered,
            defer: false
        )
        window = w
        keeper = WindowBoundsKeeper(port: port)
        self.onVisibility = onVisibility
        self.onChrome = onChrome
        super.init()
        w.title = "Orrery"
        w.minSize = WindowSpec.mainMin
        w.isReleasedWhenClosed = false
        w.collectionBehavior.insert(.fullScreenPrimary)
        w.tabbingMode = .disallowed
        w.delegate = self
        w.backgroundColor = background
        w.appearance = appearance
        w.titlebarAppearsTransparent = true
        w.titleVisibility = .hidden
        if let toolbar {
            w.toolbar = toolbar
            w.toolbarStyle = .unifiedCompact
        }
        w.contentView = content
        keeper.restore(w)
    }

    var isShown: Bool { window.isVisible }

    func show() {
        window.makeKeyAndOrderFront(nil)
    }

    func saveBounds() {
        keeper.save(window)
    }

    func restoreBounds() {
        keeper.restore(window)
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        keeper.save(sender)
        let hide = WindowPolicy.close(isMain: true) == .hide
        if hide { sender.orderOut(nil) }
        return !hide
    }

    func windowDidEndLiveResize(_ notification: Notification) {
        keeper.save(window)
    }

    func windowDidMove(_ notification: Notification) {
        keeper.save(window)
    }

    func windowDidEnterFullScreen(_ notification: Notification) {
        onChrome()
    }

    func windowDidExitFullScreen(_ notification: Notification) {
        onChrome()
        keeper.save(window)
    }

    func windowDidChangeOcclusionState(_ notification: Notification) {
        report()
    }

    func windowDidBecomeKey(_ notification: Notification) {
        report()
    }

    func windowDidResignKey(_ notification: Notification) {
        report()
    }

    func windowDidMiniaturize(_ notification: Notification) {
        report()
    }

    func windowDidDeminiaturize(_ notification: Notification) {
        report()
    }

    private func report() {
        let visible = window.isVisible && window.occlusionState.contains(.visible) && !window.isMiniaturized
        onVisibility(visible, window.isKeyWindow)
    }
}
