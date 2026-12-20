import SwiftUI
import OrreryBridge
import OrreryUI

public struct WorkspaceView<Pane: View>: View {
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane

    public init(model: WorkspaceModel, hooks: WorkspaceHooks, @ViewBuilder pane: @escaping (PaneTab, Bool) -> Pane) {
        self.model = model
        self.hooks = hooks
        self.pane = pane
    }

    public var body: some View {
        Group {
            if model.layout.isEmpty {
                EmptyState(.split, title: L.s("ws.empty.title"), message: L.s("ws.empty.message")) {
                    KitButton(L.s("ws.newShell"), icon: .terminal, variant: .primary, shortcut: CommandId.newShell.shortcut, action: hooks.newShell)
                }
                .kitSurface(.surface)
            } else {
                GeometryReader { geo in
                    VStack(spacing: 0) {
                        if model.layout.groups.count > 1 { StageBar(model: model, canvas: geo.size) }
                        WorkspaceCanvas(model: model, hooks: hooks, pane: pane)
                    }
                }
            }
        }
        .kitSurface(.seam)
        .elevation(.raised, surface: .seam)
        .overlay {
            if let request = model.agentChoice {
                AgentChoiceDialog(candidates: request.candidates, pick: { id in
                    model.agentChoice = nil
                    request.pick(id)
                }, dismiss: { model.agentChoice = nil })
            }
        }
    }
}

struct GroupView<Pane: View>: View {
    @Environment(ThemeStore.self) private var theme
    let group: PaneGroup
    let focused: Bool
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane
    var dragHandle: PaneDragHandle?

    @ViewBuilder
    private func terminalVeil(_ tab: PaneTab) -> some View {
        if PaneFocusDim.dimmed(tab: tab, focused: focused, shownGroups: model.shownGroupIds.count, zoomed: model.zoomActiveId != nil, hasFocusedGroup: model.layout.focusedGroupId != nil) {
            Rectangle()
                .fill(theme.palette.terminal.background.with(alpha: PaneFocusDim.veilAlpha()).color)
                .allowsHitTesting(false)
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            let activeIndex = group.tabs.firstIndex { $0.id == group.active?.id } ?? -1
            TabStrip {
                ForEach(Array(group.tabs.enumerated()), id: \.element.id) { index, tab in
                    if model.renamingTabId == tab.id {
                        TabRenameField(initial: tab.title) { name in
                            model.layout.renameTab(tab.id, to: name)
                            model.renamingTabId = nil
                        } cancel: {
                            model.renamingTabId = nil
                        }
                    } else {
                        Tab(tab.title, active: tab.id == group.active?.id, groupFocused: focused, dividerAfter: TabDivider.between(active: activeIndex, count: group.tabs.count, index: index)) {
                            model.layout.activate(tab.id)
                        } onClose: {
                            hooks.closeTab(tab.id)
                        } onMore: {
                            KitMenu.pop(TabMenu.entries(tab: tab, model: model, hooks: hooks))
                        } onDoubleTap: {
                            model.layout.activate(tab.id)
                            model.renamingTabId = tab.id
                        } leading: {
                            if let status = hooks.tabStatus(tab) {
                                StatusIcon(status, size: .sm)
                            } else {
                                KitIcon(tab.icon, size: .sm, tone: .tertiary)
                            }
                        }
                        .draggable(CanvasDropPayload.tabPayload(tab.id))
                        .kitContextMenu(TabMenu.entries(tab: tab, model: model, hooks: hooks))
                    }
                }
            } trailing: {
                IconButton(.plus, label: L.s("ws.newShell")) {
                    model.layout.focus(group: group.id)
                    hooks.newShell()
                }
            }
            if let active = group.active {
                PaneHeader(tab: active, info: hooks.header(active), focused: focused, model: model, hooks: hooks, dragHandle: dragHandle)
                pane(active, focused)
                    .id(active.id)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .overlay { terminalVeil(active) }
            } else {
                EmptyState(.terminal, title: L.s("ws.group.empty.title"), message: L.s("ws.group.empty.message"))
            }
        }
        .kitSurface(.surface)
        .simultaneousGesture(TapGesture().onEnded { model.layout.focus(group: group.id) })
    }
}
