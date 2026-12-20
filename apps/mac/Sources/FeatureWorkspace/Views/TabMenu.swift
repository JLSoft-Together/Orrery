import SwiftUI
import OrreryBridge
import OrreryUI

@MainActor
enum TabMenu {
    static func entries(tab: PaneTab, model: WorkspaceModel, hooks: WorkspaceHooks) -> [MenuEntry] {
        guard let ctx = model.tabMenuContext(tabId: tab.id) else { return [] }
        return TabMenuPlan.make(ctx).map { item in
            MenuEntry(
                id: id(item.action), title: title(item.action, model: model), icon: icon(item.action), shortcut: shortcut(item.action),
                disabled: item.disabled, destructive: item.action == .close || item.action == .closeOthers, separatorBefore: item.separatorBefore
            ) { run(item.action, tab: tab, model: model, hooks: hooks) }
        }
    }

    static func id(_ a: TabMenuAction) -> String {
        switch a {
        case .move(let g): "tab-move-\(g)"
        default: "tab-\(String(describing: a))"
        }
    }

    static func title(_ a: TabMenuAction, model: WorkspaceModel) -> String {
        switch a {
        case .open: L.s("ws.tab.open")
        case .rename: L.s("ws.tab.rename")
        case .resetName: L.s("ws.tab.resetName")
        case .move(let g): L.f("ws.tab.moveTo", model.layout.groups.first { $0.id == g }?.active?.title ?? g)
        case .moveNone: L.s("ws.tab.noTargets")
        case .zoom: L.s("ws.pane.zoom")
        case .unzoom: L.s("ws.pane.unzoom")
        case .dim: L.s("ws.tab.dim")
        case .undim: L.s("ws.tab.undim")
        case .close: L.s(CommandId.closeTab.titleKey)
        case .closeOthers: L.s("ws.tab.closeOthers")
        }
    }

    static func icon(_ a: TabMenuAction) -> Icon {
        switch a {
        case .open: .jump
        case .rename, .resetName: .rename
        case .move, .moveNone: .layouts
        case .zoom, .unzoom: .zoom
        case .dim, .undim: .focus
        case .close, .closeOthers: .close
        }
    }

    static func shortcut(_ a: TabMenuAction) -> Shortcut? {
        switch a {
        case .zoom, .unzoom: CommandId.paneZoom.shortcut
        case .close: CommandId.closeTab.shortcut
        default: nil
        }
    }

    static func run(_ a: TabMenuAction, tab: PaneTab, model: WorkspaceModel, hooks: WorkspaceHooks) {
        switch a {
        case .open: model.activate(tab.id)
        case .rename:
            model.activate(tab.id)
            model.renamingTabId = tab.id
        case .resetName: model.layout.resetTabName(tab.id)
        case .move(let g): _ = model.layout.moveTab(tab.id, onto: g, zone: "center")
        case .moveNone: break
        case .zoom, .unzoom:
            model.activate(tab.id)
            model.toggleZoom()
        case .dim, .undim: model.dimInactive.toggle()
        case .close: hooks.closeTab(tab.id)
        case .closeOthers:
            let ids = model.layout.siblingIds(of: tab.id)
            if let batch = hooks.closeTabs { batch(ids) } else { ids.forEach(hooks.closeTab) }
        }
    }
}

struct TabRenameField: View {
    @State private var draft: String
    let commit: (String) -> Void
    let cancel: () -> Void

    init(initial: String, commit: @escaping (String) -> Void, cancel: @escaping () -> Void) {
        _draft = State(initialValue: initial)
        self.commit = commit
        self.cancel = cancel
    }

    var body: some View {
        KitTextField(L.s("ws.tab.rename.placeholder"), text: $draft, autoFocus: true, id: "tab-rename", appearance: .bare) { key in
            switch key {
            case .submit: commit(draft)
            case .cancel: cancel()
            default: return false
            }
            return true
        }
        .onChange(of: draft) { _, v in
            if v.count > TabName.maxLength { draft = String(v.prefix(TabName.maxLength)) }
        }
        .padding(.horizontal, Dim.Tabs.padX)
        .frame(height: Dim.Tabs.height)
        .frame(minWidth: Dim.Tabs.min, maxWidth: Dim.Tabs.max)
        .shapeChrome(KitShape.control, fill: .clear, focused: true)
        .accessibilityLabel(L.s("ws.tab.rename"))
    }
}
