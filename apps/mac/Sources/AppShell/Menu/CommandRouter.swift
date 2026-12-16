import AppKit
import OrreryUI
import Router

struct MenuItemState: Equatable {
    var enabled = true
    var check: Bool?
}

enum RegistryCommands {
    static let map: [String: CommandId] = [
        "settings": .settings,
        "palette": .palette,
        "wsNew": .newShell,
        "wsSplitRight": .splitRight,
        "wsClose": .closeTab,
        "wsReopen": .reopenClosed,
        "wsFocusMode": .focusMode,
        "wsProjects": .projects,
        "wsExplorer": .files,
        "wsPrompts": .prompts,
        "wsShareMode": .shareMode,
    ]

    static var mapped: Set<CommandId> { Set(map.values) }

    static func resolve(_ id: String) -> CommandId? {
        map[id] ?? CommandId(rawValue: id)
    }
}

@MainActor
final class CommandRouter {
    private let perform: (CommandId) -> Void
    private let modalOpen: () -> Bool
    private let emptyClose: () -> Bool

    init(perform: @escaping (CommandId) -> Void, modalOpen: @escaping () -> Bool = { false }, emptyClose: @escaping () -> Bool = { false }) {
        self.perform = perform
        self.modalOpen = modalOpen
        self.emptyClose = emptyClose
    }

    func canHandle(_ id: String) -> Bool {
        RegistryCommands.resolve(id) != nil
    }

    @discardableResult
    func dispatch(_ id: String) -> Bool {
        guard let cmd = RegistryCommands.resolve(id) else { return false }
        if modalOpen(), id.hasPrefix("ws") { return false }
        if cmd == .closeTab, emptyClose() { return true }
        perform(cmd)
        return true
    }
}

@MainActor
enum AppMenuState {
    static func make(_ app: AppModel) -> (String) -> MenuItemState {
        { id in
            switch id {
            case "wsReopen": MenuItemState(enabled: app.workspace.layout.canReopen)
            case "wsFocusMode": MenuItemState(check: app.focusMode)
            default: MenuItemState()
            }
        }
    }
}
