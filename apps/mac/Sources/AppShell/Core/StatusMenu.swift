import AppKit
import ServiceManagement
import OrreryBridge
import OrreryUI
import Router
import FeatureNotify

@MainActor
final class StatusMenu: NSObject, NSMenuDelegate {
    private let item: NSStatusItem
    private let app: AppModel
    private let show: () -> Void
    private var summary = TraySummary(waiting: [], total: 0)
    private var gate = AttentionGate()

    init(app: AppModel, show: @escaping () -> Void) {
        self.app = app
        self.show = show
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        super.init()
        let menu = NSMenu()
        menu.delegate = self
        item.menu = menu
        item.button?.image = NSImage(systemSymbolName: Icon.orbit.rawValue, accessibilityDescription: "Orrery")
        item.button?.imagePosition = .imageLeading
        refresh()
    }

    func refresh() {
        summary = TraySummary.build(app.machineStates.map { (info: $0.info, state: $0.state) })
        item.button?.title = summary.badge.map { " \($0)" } ?? ""
        item.button?.setAccessibilityLabel(L.f("tray.waiting", summary.total))
        NSApp.dockTile.badgeLabel = summary.badge
        if gate.shouldBounce(waiting: summary.total, active: NSApp.isActive) {
            NSApp.requestUserAttention(.informationalRequest)
        }
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        let head = NSMenuItem(title: summary.total > 0 ? L.f("tray.waiting", summary.total) : L.s("tray.none"), action: nil, keyEquivalent: "")
        head.isEnabled = false
        menu.addItem(head)
        for e in summary.waiting {
            let label = e.project.isEmpty ? e.title : "\(e.project): \(e.title)"
            let row = NSMenuItem(title: label, action: #selector(openEntry(_:)), keyEquivalent: "")
            row.target = self
            row.representedObject = e.id
            row.image = NSImage(systemSymbolName: Icon.waiting.rawValue, accessibilityDescription: L.s("status.waiting"))
            menu.addItem(row)
        }
        if summary.total > summary.waiting.count {
            let more = NSMenuItem(title: L.f("away.more", summary.total - summary.waiting.count), action: nil, keyEquivalent: "")
            more.isEnabled = false
            menu.addItem(more)
        }
        menu.addItem(.separator())
        let open = NSMenuItem(title: L.s("tray.open"), action: #selector(openApp), keyEquivalent: "")
        open.target = self
        menu.addItem(open)
        let quit = NSMenuItem(title: L.s("menu.quit"), action: #selector(NSApplication.terminate(_:)), keyEquivalent: "")
        menu.addItem(quit)
    }

    @objc private func openEntry(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String, let e = summary.waiting.first(where: { $0.id == id }) else { return }
        show()
        app.openSession(e.ref)
    }

    @objc private func openApp() {
        show()
    }

    func remove() {
        NSStatusBar.system.removeStatusItem(item)
    }
}

enum LoginItem {
    static func get() -> Bool? {
        guard Bundle.main.bundleIdentifier != nil else { return nil }
        return SMAppService.mainApp.status == .enabled
    }

    static func set(_ on: Bool) -> Bool? {
        guard Bundle.main.bundleIdentifier != nil else { return nil }
        do {
            if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            CoreLog.line("warn", "login item change failed")
        }
        return get()
    }
}

enum QuitGuard {
    static func message(running: Int) -> String? {
        running > 0 ? L.f("quit.running", running) : nil
    }

    @MainActor
    static func confirm(running: Int) -> Bool {
        guard let text = message(running: running) else { return true }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L.s("quit.title")
        alert.informativeText = text
        alert.addButton(withTitle: L.s("quit.confirm"))
        alert.addButton(withTitle: L.s("action.cancel"))
        return alert.runModal() == .alertFirstButtonReturn
    }
}
