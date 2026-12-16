import AppKit
import FeatureSettings
import OrreryUI
import Router

@MainActor
final class MenuTarget: NSObject, NSMenuItemValidation {
    let router: CommandRouter
    var state: (String) -> MenuItemState
    var coreDisabled: Set<String> = []
    var pickThemeHook: (ThemeId) -> Void
    var helpHook: () -> Void
    var dialogHook: (SettingsDialog) -> Void

    init(router: CommandRouter, state: @escaping (String) -> MenuItemState = { _ in MenuItemState() }, pickTheme: @escaping (ThemeId) -> Void = { _ in }, help: @escaping () -> Void = {}, dialog: @escaping (SettingsDialog) -> Void = { _ in }) {
        self.router = router
        self.state = state
        self.pickThemeHook = pickTheme
        self.helpHook = help
        self.dialogHook = dialog
    }

    static func make(app: AppModel, window: NSWindow) -> MenuTarget {
        let router = CommandRouter(
            perform: { [weak app] in app?.perform($0) },
            modalOpen: { [weak app] in app?.overlay != nil },
            emptyClose: { [weak app, weak window] in
                guard let app, app.workspace.layout.isEmpty else { return false }
                window?.orderOut(nil)
                return true
            }
        )
        Self.offerWhatsNew(app)
        return MenuTarget(router: router, state: AppMenuState.make(app), pickTheme: { [weak app] in app?.theme.id = $0 }, help: { [weak app] in app?.showHelp() }, dialog: { [weak app] d in
            app?.settings.open(d)
            app?.openSettingsWindow?()
        })
    }

    static func offerWhatsNew(_ app: AppModel) {
        guard ProcessInfo.processInfo.environment["ORRERY_SNAPSHOT_DIR"] == nil else { return }
        Task { @MainActor [weak app] in
            try? await Task.sleep(for: .seconds(4))
            guard let app, app.settings.whatsNew.offer(fresh: WhatsNewModel.isFresh()) else { return }
            app.settings.open(.whatsNew)
            app.openSettingsWindow?()
        }
    }

    @objc func run(_ sender: NSMenuItem) {
        guard let raw = sender.representedObject as? String else { return }
        router.dispatch(raw)
    }

    @objc func showHelp(_ sender: NSMenuItem) {
        helpHook()
    }

    @objc func showDialog(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let d = SettingsDialog(rawValue: raw) { dialogHook(d) }
    }

    @objc func pickTheme(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let id = ThemeId(rawValue: raw) { pickThemeHook(id) }
    }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard item.action == #selector(run(_:)), let id = item.representedObject as? String else { return true }
        let s = state(id)
        if let check = s.check { item.state = check ? .on : .off }
        return s.enabled && router.canHandle(id) && !coreDisabled.contains(id)
    }
}
