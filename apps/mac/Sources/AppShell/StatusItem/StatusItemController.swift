import AppKit
import OrreryBridge
import OrreryUI
import Router
import FeatureNotify

struct StatusItemActions {
    var open: () -> Void
    var compact: () -> Void
    var logs: () -> Void
    var openSession: (SessionRef) -> Void
}

@MainActor
final class StatusItemController: NSObject, NSMenuDelegate {
    private let item: NSStatusItem
    private let app: AppModel
    private let actions: StatusItemActions
    private let dock: DockController
    private var summary = TraySummary(waiting: [], total: 0)
    private var model = TrayModel()
    private var gate = TrayGate()
    private var menuOpen = false
    private var timer: DispatchWorkItem?

    init(app: AppModel, dock: DockController, actions: StatusItemActions) {
        self.app = app
        self.dock = dock
        self.actions = actions
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        super.init()
        let menu = NSMenu()
        menu.delegate = self
        item.menu = menu
        item.button?.imagePosition = .imageLeading
        refresh()
    }

    func refresh() {
        summary = TraySummary.build(app.machineStates.map { (info: $0.info, state: $0.state) })
        model.waiting = TrayWaiting(
            total: summary.total,
            running: summary.running,
            errors: summary.errors,
            rows: summary.waiting.map { TrayRow(id: $0.id, agent: "", project: $0.project, question: $0.title) }
        )
        model.login = LoginItem.get()
        dock.update(waiting: summary.total)
        pump()
    }

    func relabel() {
        gate.release()
        pump()
    }

    private func pump() {
        guard !menuOpen else { return }
        switch gate.poll(model.view(), now: Date()) {
        case .skip: break
        case .apply(let view): apply(view)
        case .wait(let delay):
            timer?.cancel()
            let work = DispatchWorkItem { [weak self] in
                MainActor.assumeIsolated {
                    self?.gate.release()
                    self?.pump()
                }
            }
            timer = work
            DispatchQueue.main.asyncAfter(deadline: .now() + delay, execute: work)
        }
    }

    private func apply(_ view: TrayView) {
        guard let button = item.button else { return }
        let image = NSImage(systemSymbolName: view.icon.symbol, accessibilityDescription: "Orrery")
        image?.isTemplate = view.icon.isTemplate
        let tint: NSColor = view.icon == .error ? .systemRed : .systemOrange
        button.image = view.icon.isTemplate ? image : image?.withSymbolConfiguration(.init(paletteColors: [tint]))
        button.title = view.title.isEmpty ? "" : " \(view.title)"
        button.toolTip = view.tooltip
        button.setAccessibilityLabel(view.tooltip)
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menuOpen = true
        model.login = LoginItem.get()
        menu.removeAllItems()
        for entry in model.view().items { menu.addItem(makeItem(entry)) }
    }

    func menuDidClose(_ menu: NSMenu) {
        menuOpen = false
        gate.release()
        pump()
    }

    private func makeItem(_ entry: TrayItem) -> NSMenuItem {
        switch entry {
        case .separator:
            return .separator()
        case .header(let label):
            let head = NSMenuItem(title: label, action: nil, keyEquivalent: "")
            head.isEnabled = false
            return head
        case .waiting(let id, let label):
            let row = NSMenuItem(title: label, action: #selector(openEntry(_:)), keyEquivalent: "")
            row.target = self
            row.representedObject = id
            row.image = NSImage(systemSymbolName: Icon.waiting.rawValue, accessibilityDescription: L.s("status.waiting"))
            return row
        case .action(let action, let label, let enabled):
            return actionItem(action, label: label, enabled: enabled, checked: false)
        case .check(let action, let label, let enabled, let checked):
            return actionItem(action, label: label, enabled: enabled, checked: checked)
        }
    }

    private func actionItem(_ action: TrayAction, label: String, enabled: Bool, checked: Bool) -> NSMenuItem {
        let row = NSMenuItem(title: label, action: #selector(trayAction(_:)), keyEquivalent: "")
        row.target = self
        row.isEnabled = enabled
        row.state = checked ? .on : .off
        row.tag = Self.tag(action)
        return row
    }

    private static func tag(_ a: TrayAction) -> Int {
        switch a {
        case .open: 1
        case .compact: 2
        case .login: 3
        case .logs: 4
        case .quit: 5
        }
    }

    @objc private func trayAction(_ sender: NSMenuItem) {
        switch sender.tag {
        case 1: actions.open()
        case 2: actions.compact()
        case 3: _ = LoginItem.set(sender.state != .on)
        case 4: actions.logs()
        case 5: NSApp.terminate(nil)
        default: break
        }
    }

    @objc private func openEntry(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String, let e = summary.waiting.first(where: { $0.id == id }) else { return }
        actions.openSession(e.ref)
    }

    func remove() {
        timer?.cancel()
        NSStatusBar.system.removeStatusItem(item)
    }
}
