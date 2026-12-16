import AppKit
import SwiftUI
import OrreryUI
import FeatureSettings
import Router

enum SettingsSize {
    static func encode(_ size: CGSize) -> String {
        "\(Int(size.width.rounded()))x\(Int(size.height.rounded()))"
    }

    static func decode(_ raw: String?, visible: CGSize?) -> CGSize {
        let parts = raw?.split(separator: "x").compactMap { Double($0) } ?? []
        guard parts.count == 2, parts[0] > 0, parts[1] > 0 else {
            return WindowGeometry.clamp(WindowSpec.settings, min: WindowSpec.settingsMin, in: visible)
        }
        return WindowGeometry.clamp(CGSize(width: parts[0], height: parts[1]), min: WindowSpec.settingsMin, in: visible)
    }
}

@MainActor
final class SettingsWindow: NSObject, NSWindowDelegate {
    private var window: NSWindow?
    private let defaults: UserDefaults
    let app: AppModel

    init(app: AppModel, defaults: UserDefaults = .standard) {
        self.app = app
        self.defaults = defaults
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

    func windowDidEndLiveResize(_ notification: Notification) {
        saveSize()
    }

    func windowWillClose(_ notification: Notification) {
        saveSize()
    }

    func saveSize() {
        guard let w = window, !w.styleMask.contains(.fullScreen) else { return }
        defaults.set(SettingsSize.encode(w.contentRect(forFrameRect: w.frame).size), forKey: WindowSpec.settingsSizeKey)
    }

    private func make() -> NSWindow {
        let visible = (NSScreen.main ?? NSScreen.screens.first)?.visibleFrame.size
        let size = SettingsSize.decode(defaults.string(forKey: WindowSpec.settingsSizeKey), visible: visible)
        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        w.isReleasedWhenClosed = false
        w.tabbingMode = .disallowed
        w.minSize = WindowSpec.settingsMin
        w.delegate = self
        w.identifier = NSUserInterfaceItemIdentifier("settings")
        w.contentView = NSHostingView(rootView: SettingsView(model: app.settings))
        w.center()
        return w
    }
}
