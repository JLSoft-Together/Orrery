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
    }
}

struct GroupView<Pane: View>: View {
    @Environment(ThemeStore.self) private var theme
    let group: PaneGroup
    let focused: Bool
    @Bindable var model: WorkspaceModel
    @State private var moreTabId: String?
    @State private var stripWidth: CGFloat = 0
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane
    var dragHandle: PaneDragHandle?
    var tabFrames: TabFrameBook?
    var springTab: String?

    private func moreBinding(_ id: String) -> Binding<Bool> {
        Binding(get: { moreTabId == id }, set: { if !$0, moreTabId == id { moreTabId = nil } })
    }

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
            let activeAt = group.tabs.firstIndex { $0.id == group.active?.id }
            let overflow = TabOverflow.plan(count: group.tabs.count, active: activeAt, width: stripWidth, minTab: Dim.Tabs.min, gap: Dim.Tabs.stripGap, chip: Dim.Tabs.overflowChip)
            let shown = overflow.visible.map { group.tabs[$0] }
            let activeIndex = shown.firstIndex { $0.id == group.active?.id } ?? -1
            TabStrip(onWidth: { stripWidth = $0 }) {
                ForEach(Array(shown.enumerated()), id: \.element.id) { index, tab in
                    if model.renamingTabId == tab.id {
                        TabRenameField(initial: tab.title) { name in
                            model.layout.renameTab(tab.id, to: name)
                            model.renamingTabId = nil
                        } cancel: {
                            model.renamingTabId = nil
                        }
                    } else {
                        Tab(tab.title, active: tab.id == group.active?.id, groupFocused: focused, dividerAfter: TabDivider.between(active: activeIndex, count: shown.count, index: index), fx: TabFx(status: hooks.tabStatus(tab), dropTarget: springTab == tab.id)) {
                            model.layout.activate(tab.id)
                        } onClose: {
                            hooks.closeTab(tab.id)
                        } onMore: {
                            moreTabId = tab.id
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
                        .kitID("tab", tab.id)
                        .onGeometryChange(for: CGRect.self) { $0.frame(in: .named(CanvasSpace.name)) } action: { tabFrames?.set(tab.id, group: group.id, rect: $0) }
                        .onDisappear { tabFrames?.set(tab.id, group: group.id, rect: nil) }
                        .draggable(CanvasDropPayload.tabPayload(tab.id))
                        .kitContextMenu(TabMenu.entries(tab: tab, model: model, hooks: hooks))
                        .kitMenuPopover(isPresented: moreBinding(tab.id), entries: TabMenu.entries(tab: tab, model: model, hooks: hooks))
                    }
                }
                if overflow.isOverflowing {
                    let hidden = overflow.hidden.map { group.tabs[$0] }
                    TabOverflowChip(hidden: hidden, tone: TabOverflowTone.tone(hidden.map(hooks.tabStatus)), activate: { model.activate($0) }, close: { hooks.closeTab($0) })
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
