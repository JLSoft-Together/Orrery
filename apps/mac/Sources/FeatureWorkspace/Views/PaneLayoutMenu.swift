import SwiftUI
import OrreryBridge
import OrreryUI

@MainActor
enum PaneLayoutMenu {
    static func title(_ a: PaneLayoutAction, zoomed: Bool) -> String {
        switch a {
        case .splitRight: L.s(CommandId.splitRight.titleKey)
        case .splitDown: L.s("ws.pane.splitDown")
        case .focus: L.s("ws.pane.focus")
        case .swap: L.s("ws.pane.swap")
        case .zoom: L.s(zoomed ? "ws.pane.unzoom" : "ws.pane.zoom")
        case .detach: L.s("ws.pane.detach")
        case .close: L.s(CommandId.closeTab.titleKey)
        }
    }

    static func icon(_ a: PaneLayoutAction) -> Icon {
        switch a {
        case .splitRight, .splitDown: .split
        case .focus: .focus
        case .swap: .layouts
        case .zoom: .zoom
        case .detach: .expand
        case .close: .close
        }
    }

    static func shortcut(_ a: PaneLayoutAction) -> Shortcut? {
        switch a {
        case .splitRight: CommandId.splitRight.shortcut
        case .zoom: CommandId.paneZoom.shortcut
        case .close: CommandId.closeTab.shortcut
        default: nil
        }
    }

    static func entries(model: WorkspaceModel, tab: PaneTab, hooks: WorkspaceHooks) -> [MenuEntry] {
        let ctx = model.paneLayoutContext(for: tab)
        return ctx.items.map { item in
            MenuEntry(id: "layout-\(item.action.rawValue)", title: title(item.action, zoomed: ctx.zoomed), icon: icon(item.action), shortcut: shortcut(item.action), separatorBefore: item.separatorBefore) {
                switch item.action {
                case .close: hooks.closeTab(tab.id)
                case .splitRight:
                    model.layout.activate(tab.id)
                    hooks.splitRight()
                default: model.runPaneLayout(item.action, tab: tab)
                }
            }
        }
    }
}
