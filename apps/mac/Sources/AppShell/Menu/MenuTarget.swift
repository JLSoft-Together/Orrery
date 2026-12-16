import AppKit
import OrreryUI
import Router

@MainActor
final class MenuTarget: NSObject, NSMenuItemValidation {
    let router: CommandRouter
    var state: (String) -> MenuItemState
    var coreDisabled: Set<String> = []
    var pickThemeHook: (ThemeId) -> Void
    var helpHook: () -> Void

    init(router: CommandRouter, state: @escaping (String) -> MenuItemState = { _ in MenuItemState() }, pickTheme: @escaping (ThemeId) -> Void = { _ in }, help: @escaping () -> Void = {}) {
        self.router = router
        self.state = state
        self.pickThemeHook = pickTheme
        self.helpHook = help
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
        return MenuTarget(router: router, state: AppMenuState.make(app), pickTheme: { [weak app] in app?.theme.id = $0 }, help: { [weak app] in app?.showHelp() })
    }

    @objc func run(_ sender: NSMenuItem) {
        guard let raw = sender.representedObject as? String else { return }
        router.dispatch(raw)
    }

    @objc func showHelp(_ sender: NSMenuItem) {
        helpHook()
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
