import SwiftUI
import OrreryBridge
import OrreryUI

struct PaneHeader: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    @State private var menuOpen = false
    @State private var clashOpen = false
    @State private var width: Double?
    let tab: PaneTab
    let info: PaneHeaderInfo
    let focused: Bool
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    var dragHandle: PaneDragHandle?

    var body: some View {
        let hidden = model.zoomHidden(tabId: tab.id)
        let queue = hooks.queueCount(tab)
        let plan = PaneHeadPlan.make(tab: tab, info: info, focusMode: model.isFocusMode, zoomHidden: hidden, queueCount: queue, width: width)
        HStack(spacing: Space.sm) {
            name
            Spacer(minLength: Space.sm)
            ForEach(plan.pinned, id: \.self) { slot($0, hidden: hidden, queue: queue, more: plan.more) }
            if PaneHeadPlan.showsHover(focused: focused, hovering: hovering) {
                ForEach(plan.hover, id: \.self) { slot($0, hidden: hidden, queue: queue, more: plan.more) }
            }
        }
        .padding(.leading, Dim.PaneHead.padLeft)
        .padding(.trailing, Dim.PaneHead.padRight)
        .frame(height: Dim.PaneHead.height)
        .kitSurface(.surface)
        .hairline(.bottom)
        .contentShape(Rectangle())
        .onHover { hovering = $0 }
        .onGeometryChange(for: Double.self) { Double($0.size.width) } action: { width = $0 }
        .accessibilityElement(children: .contain)
        .accessibilityActions {
            if !PaneHeadPlan.showsHover(focused: focused, hovering: hovering) {
                ForEach(plan.hover, id: \.self) { hiddenAction($0, plan: plan) }
            }
        }
        .kitID("ws", "pane-head-\(tab.id)")
    }

    @ViewBuilder private func hiddenAction(_ s: PaneHeadSlot, plan: PaneHeadPlan) -> some View {
        switch s {
        case .queue: Button(L.s("ws.queue")) { hooks.queue(tab) }
        case .adopt: Button(L.s("adopt.open")) { hooks.adopt(tab) }
        case .openFiles: Button(L.s(CommandId.files.titleKey)) { hooks.openTool(.files, tab) }
        case .openChanges: Button(L.s(CommandId.changes.titleKey)) { hooks.openTool(.changes, tab) }
        case .openLog: Button(L.s(CommandId.gitLog.titleKey)) { hooks.openTool(.log, tab) }
        case .menu: Button(L.s("ws.paneMenu")) { KitMenu.pop(PaneHeadMenu.entries(tab: tab, model: model, hooks: hooks, more: plan.more)) }
        default: EmptyView()
        }
    }

    @ViewBuilder private func limitChip(_ now: Date) -> some View {
        if let at = LimitReset.date(info.limitResetsAt, now: now) {
            HStack(spacing: Space.xxs) {
                KitIcon(.waiting, size: .sm, tone: .status(.waiting))
                KitText(L.f("m13.limit.chip", Self.resetText(at, now: now)), .caption, tone: .status(.waiting))
            }
            .fixedSize()
            .help(L.s("m13.limit.help"))
            .accessibilityElement(children: .combine)
        }
    }

    static func resetText(_ at: Date, now: Date) -> String {
        if Calendar.current.isDate(at, inSameDayAs: now) { return Format.clock(at) }
        return "\(at.formatted(.dateTime.weekday(.abbreviated).locale(L.locale))) \(Format.clock(at))"
    }

    private var name: some View {
        HStack(spacing: Space.xs) {
            if dragHandle != nil { KitIcon(.drag, size: .xs, tone: .tertiary) }
            KitText(info.machine, .caption, tone: .secondary)
            if let project = info.project {
                KitText("/", .caption, tone: .tertiary)
                KitText(project, .captionStrong)
            }
            if let branch = info.branch {
                KitText("/", .caption, tone: .tertiary)
                KitIcon(.branch, size: .xs, tone: .tertiary)
                KitText(branch, .caption, tone: .secondary, truncation: .middle)
            }
        }
        .layoutPriority(-1)
        .contentShape(Rectangle())
        .gesture(gripGesture)
        .kitID("ws", "pane-grip-\(tab.id)")
    }

    @ViewBuilder private func slot(_ s: PaneHeadSlot, hidden: Int, queue: Int, more: [PaneHeadMore]) -> some View {
        switch s {
        case .status:
            if let status = info.status {
                HStack(spacing: Space.xxs) {
                    StatusIcon(status, size: .sm)
                    KitText(L.s(status.labelKey), .caption, tone: .secondary)
                }
                .accessibilityElement(children: .combine)
            }
        case .adopt:
            HeadPill(L.s("adopt.open"), icon: .jump, help: L.s("adopt.tip"), id: "head-adopt") { hooks.adopt(tab) }
        case .limit:
            ClockReader { now in limitChip(now) }
        case .clash:
            HeadPill(L.f("ws.clash", info.clash.count), icon: .clash, tone: .status(.waiting), help: L.s("ws.clash.help"), id: "head-clash") {
                clashOpen.toggle()
            }
            .kitMenuPopover(isPresented: $clashOpen, entries: hooks.clashMenu(tab, info.clash))
        case .mcp:
            HeadPill(L.s("ws.mcp.missing"), icon: .mcpMissing, tone: .status(.waiting), help: L.s("ws.mcp.missing.help"), id: "head-mcp") {
                menuOpen.toggle()
            }
        case .changes:
            HeadPill(L.f("ws.viewChanges", info.changes ?? 0), icon: .diff, help: L.s("ws.viewChanges.help"), id: "head-changes") { hooks.openTool(.changes, tab) }
        case .queue:
            if queue > 0 {
                HeadPill(L.f("ws.queue.count", queue), icon: .queue, help: L.s("ws.queue"), id: "head-queue") { hooks.queue(tab) }
            } else {
                IconButton(.queue, label: L.s("ws.queue"), size: .sm, id: "ws-head-queue") { hooks.queue(tab) }
            }
        case .focus:
            HeadPill(L.s("ws.focus.chip"), icon: .focus, selected: true, help: L.s("ws.focus.exit"), id: "head-focus") { hooks.toggleFocus() }
        case .zoom:
            HeadPill(L.f("ws.zoom.hidden", hidden), icon: .zoom, selected: true, help: L.s("ws.pane.unzoom"), id: "zoom-chip") { model.toggleZoom() }
        case .mode:
            let next: PaneMode = tab.mode == .terminal ? .chat : .terminal
            let target = L.f("ws.mode.switchTo", L.s(next == .chat ? "ws.mode.chat" : "ws.mode.terminal"))
            HeadPill(L.s(tab.mode == .terminal ? "ws.mode.terminal" : "ws.mode.chat"), icon: tab.mode == .terminal ? .terminal : .chat,
                     help: "\(target) (\(CommandId.toggleChat.shortcut?.display ?? ""))", id: "head-mode", label: target) {
                model.layout.setMode(tab.id, next)
            }
        case .openFiles:
            IconButton(.folder, label: L.s(CommandId.files.titleKey), size: .sm, id: "ws-head-files") { hooks.openTool(.files, tab) }
        case .openChanges:
            IconButton(.diff, label: L.s(CommandId.changes.titleKey), size: .sm, id: "ws-head-changes") { hooks.openTool(.changes, tab) }
        case .openLog:
            IconButton(.branch, label: L.s(CommandId.gitLog.titleKey), size: .sm, id: "ws-head-log") { hooks.openTool(.log, tab) }
        case .menu:
            IconButton(.more, label: L.s("ws.paneMenu"), size: .sm, id: "ws-head-menu") {
                menuOpen.toggle()
            }
            .kitMenuPopover(isPresented: $menuOpen, entries: PaneHeadMenu.entries(tab: tab, model: model, hooks: hooks, more: more))
        }
    }

    private var gripGesture: some Gesture {
        DragGesture(minimumDistance: 0, coordinateSpace: .named(CanvasSpace.name))
            .onChanged { v in dragHandle?.update(v.startLocation, v.location) }
            .onEnded { _ in dragHandle?.end() }
    }
}

@MainActor
enum PaneHeadMenu {
    static func entries(tab: PaneTab, model: WorkspaceModel, hooks: WorkspaceHooks, more: [PaneHeadMore] = []) -> [MenuEntry] {
        var out: [MenuEntry] = more.map { m in
            switch m {
            case .mode:
                let next: PaneMode = tab.mode == .terminal ? .chat : .terminal
                let title = L.f("ws.mode.switchTo", L.s(next == .chat ? "ws.mode.chat" : "ws.mode.terminal"))
                return MenuEntry(id: "more.mode", title: title, icon: next == .chat ? .chat : .terminal) { model.layout.setMode(tab.id, next) }
            case .queue:
                return MenuEntry(id: "more.queue", title: L.s("ws.queue"), icon: .queue) { hooks.queue(tab) }
            case .reloadMcp:
                let gate = McpReloadGate.gate(status: hooks.header(tab).status, owned: hooks.ownsPane(tab))
                return MenuEntry(id: "more.reloadMcp", title: L.s("ws.mcp.reload"), icon: .refresh, disabled: gate != .ready, help: gate.helpKey.map { L.s($0) }) { hooks.reloadMcp(tab) }
            }
        }
        let head = out.count
        if tab.cwd != nil {
            out.append(MenuEntry(id: "files", title: L.s(CommandId.files.titleKey), icon: .folder) { hooks.openTool(.files, tab) })
            out.append(MenuEntry(id: "changes", title: L.s(CommandId.changes.titleKey), icon: .diff) { hooks.openTool(.changes, tab) })
            out.append(MenuEntry(id: "gitLog", title: L.s(CommandId.gitLog.titleKey), icon: .branch) { hooks.openTool(.log, tab) })
        }
        if let compact = hooks.compact(tab) {
            out.append(MenuEntry(id: "compact", title: L.s("compact.menu"), icon: .run) { compact() })
        }
        out.append(MenuEntry(id: "reopen", title: L.s("ws.menu.reopen"), icon: .reopen, disabled: !model.layout.canReopen) { hooks.reopenClosed() })
        out.append(MenuEntry(id: "layouts", title: L.s("ws.menu.layouts"), icon: .layouts) { hooks.showLayouts() })
        out.append(MenuEntry(id: "overview", title: L.s("ws.menu.overview"), icon: .overview) { hooks.showOverview() })
        out.append(MenuEntry(id: "focus", title: L.s(model.isFocusMode ? "ws.menu.focus.off" : "ws.menu.focus.on"), icon: .focus) { hooks.toggleFocus() })
        var layout = PaneLayoutMenu.entries(model: model, tab: tab, hooks: hooks)
        if !layout.isEmpty { layout[0].separatorBefore = true }
        if head > 0, out.count > head { out[head].separatorBefore = true }
        return out + layout
    }
}

struct HeadPill: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let title: String
    let icon: Icon
    let tone: Tone
    let selected: Bool
    let help: String
    let id: String
    let label: String?
    let action: () -> Void

    init(_ title: String, icon: Icon, tone: Tone = .secondary, selected: Bool = false, help: String, id: String, label: String? = nil, action: @escaping () -> Void) {
        self.label = label
        self.title = title
        self.icon = icon
        self.tone = tone
        self.selected = selected
        self.help = help
        self.id = id
        self.action = action
    }

    var body: some View {
        let p = theme.palette
        let fill = selected ? p.selected : hovering ? p.hover : p.ink.with(alpha: Dim.PaneHead.renameFill)
        Button(action: action) {
            HStack(spacing: Space.xxs) {
                Image(systemName: icon.rawValue).kitFont(size: Dim.PaneHead.badgeText)
                Text(title).kitFont(size: Dim.PaneHead.badgeText, weight: .medium).lineLimit(1)
            }
            .foregroundStyle(tone.rgba(p).color)
            .padding(.horizontal, Dim.PaneHead.badgePadX)
            .frame(height: Dim.PaneHead.badgeHeight)
            .background(Capsule().fill(fill.color))
            .overlay { if focused { Capsule().strokeBorder(p.accent.color, lineWidth: Dim.Button.ring / 2) } }
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .onHover { hovering = $0 }
        .help(help)
        .accessibilityLabel(label ?? title)
        .accessibilityHint(help)
        .kitID("ws", id)
    }
}
