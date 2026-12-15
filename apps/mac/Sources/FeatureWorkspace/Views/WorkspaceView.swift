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
                GeometryReader { geo in groups(width: geo.size.width) }
            }
        }
        .kitSurface(.seam)
        .elevation(.raised, surface: .seam)
    }

    private func groups(width: CGFloat) -> some View {
        let groups = model.layout.groups
        let total = groups.reduce(0) { $0 + $1.weight }
        let usable = max(width - CGFloat(max(groups.count - 1, 0)) * Size.seam, 1)
        return HStack(spacing: Size.seam) {
            ForEach(Array(groups.enumerated()), id: \.element.id) { index, group in
                GroupView(
                    group: group,
                    focused: group.id == (model.layout.focusedGroupId ?? groups.first?.id),
                    model: model,
                    hooks: hooks,
                    pane: pane
                )
                .frame(width: usable * CGFloat(group.weight / max(total, 0.0001)))
                .overlay(alignment: .trailing) {
                    if index < groups.count - 1 {
                        SplitDivider { dx in
                            model.layout.resize(seam: index, delta: Double(dx / usable) * total)
                        } onReset: {
                            model.layout.equalize()
                        }
                        .offset(x: Size.seamHit / 2 + Size.seam / 2)
                    }
                }
            }
        }
    }
}

struct GroupView<Pane: View>: View {
    let group: PaneGroup
    let focused: Bool
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane

    var body: some View {
        VStack(spacing: 0) {
            TabStrip {
                ForEach(group.tabs) { tab in
                    Tab(tab.title, active: tab.id == group.active?.id, groupFocused: focused) {
                        model.layout.activate(tab.id)
                    } onClose: {
                        hooks.closeTab(tab.id)
                    } leading: {
                        if let status = hooks.tabStatus(tab) {
                            StatusIcon(status, size: .sm)
                        } else {
                            KitIcon(tab.icon, size: .sm, tone: .tertiary)
                        }
                    }
                }
            } trailing: {
                IconButton(.plus, label: L.s("ws.newShell")) {
                    model.layout.focus(group: group.id)
                    hooks.newShell()
                }
            }
            if let active = group.active {
                PaneHeader(tab: active, info: hooks.header(active), model: model, hooks: hooks)
                pane(active, focused)
                    .id(active.id)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                EmptyState(.terminal, title: L.s("ws.group.empty.title"), message: L.s("ws.group.empty.message"))
            }
        }
        .kitSurface(.surface)
        .simultaneousGesture(TapGesture().onEnded { model.layout.focus(group: group.id) })
    }
}

struct PaneHeader: View {
    let tab: PaneTab
    let info: PaneHeaderInfo
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks

    var body: some View {
        HStack(spacing: Space.md) {
            HStack(spacing: Space.xs) {
                KitText(info.machine, .small, tone: .secondary)
                if let project = info.project {
                    KitText("/", .small, tone: .tertiary)
                    KitText(project, .smallStrong)
                }
                if let branch = info.branch {
                    KitText("/", .small, tone: .tertiary)
                    KitIcon(.branch, size: .xs, tone: .tertiary)
                    KitText(branch, .small, tone: .secondary, truncation: .middle)
                }
            }
            .layoutPriority(-1)
            Spacer(minLength: Space.md)
            if !info.clash.isEmpty {
                KitMenuButton(L.f("ws.clash", info.clash.count), icon: .clash, variant: .secondary, entries: hooks.clashMenu(tab, info.clash))
                    .help(L.s("ws.clash.help"))
            }
            if tab.session != nil || tab.source == .shell {
                let q = hooks.queueCount(tab)
                IconButton(.queue, label: q > 0 ? L.f("ws.queue.count", q) : L.s("ws.queue")) { hooks.queue(tab) }
            }
            if let n = info.changes, n > 0 {
                FilterChip(L.f("ws.viewChanges", n), icon: .diff, selected: false) { hooks.openTool(.changes, tab) }
                    .help(L.s("ws.viewChanges.help"))
            }
            if model.isFocusMode {
                FilterChip(L.s("ws.focus.chip"), icon: .focus, selected: true) { hooks.toggleFocus() }
                    .help(L.s("ws.focus.exit"))
            }
            if let status = info.status { StatusBadge(status) }
            if tab.sessionId != nil {
                Segmented(
                    [(PaneMode.terminal, L.s("ws.mode.terminal")), (PaneMode.chat, L.s("ws.mode.chat"))],
                    selection: Binding(get: { tab.mode }, set: { model.layout.setMode(tab.id, $0) })
                )
                KeyHint(CommandId.toggleChat.shortcut!)
            }
            MenuButton(.more, label: L.s("ws.paneMenu"), entries: menu)
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.paneHead)
        .kitSurface(.surface)
        .hairline(.bottom)
    }

    private var menu: [MenuEntry] {
        var out: [MenuEntry] = []
        if tab.cwd != nil {
            out.append(MenuEntry(id: "files", title: L.s(CommandId.files.titleKey), icon: .folder) { hooks.openTool(.files, tab) })
            out.append(MenuEntry(id: "changes", title: L.s(CommandId.changes.titleKey), icon: .diff) { hooks.openTool(.changes, tab) })
        }
        out.append(MenuEntry(id: "reopen", title: L.s("ws.menu.reopen"), icon: .reopen, disabled: !model.layout.canReopen) { hooks.reopenClosed() })
        out.append(MenuEntry(id: "layouts", title: L.s("ws.menu.layouts"), icon: .layouts) { hooks.showLayouts() })
        out.append(MenuEntry(id: "overview", title: L.s("ws.menu.overview"), icon: .overview) { hooks.showOverview() })
        out.append(MenuEntry(id: "focus", title: L.s(model.isFocusMode ? "ws.menu.focus.off" : "ws.menu.focus.on"), icon: .focus) { hooks.toggleFocus() })
        out.append(MenuEntry(id: "split", title: L.s(CommandId.splitRight.titleKey), icon: .split) { hooks.splitRight() })
        out.append(MenuEntry(id: "close", title: L.s(CommandId.closeTab.titleKey), icon: .close) { hooks.closeTab(tab.id) })
        return out
    }
}
