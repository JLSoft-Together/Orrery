import AppKit
import SwiftUI
import OrreryUI
import FeatureSettings
import Router

@MainActor
final class SettingsWindow {
    private var window: NSWindow?
    let app: AppModel

    init(app: AppModel) {
        self.app = app
    }

    var nsWindow: NSWindow? { window }

    func show() {
        let w = window ?? make()
        window = w
        w.title = L.s("settings.title")
        w.backgroundColor = app.theme.palette.surface.nsColor
        w.appearance = NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua)
        w.makeKeyAndOrderFront(nil)
    }

    func retheme() {
        guard let w = window else { return }
        w.backgroundColor = app.theme.palette.surface.nsColor
        w.appearance = NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua)
    }

    func relocalize() {
        guard let w = window else { return }
        w.title = L.s("settings.title")
        w.contentView = NSHostingView(rootView: SettingsView(model: app.settings))
    }

    private func make() -> NSWindow {
        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: Size.settingsLarge),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        w.isReleasedWhenClosed = false
        w.tabbingMode = .disallowed
        w.minSize = Size.settings
        w.contentView = NSHostingView(rootView: SettingsView(model: app.settings))
        w.center()
        return w
    }
}
