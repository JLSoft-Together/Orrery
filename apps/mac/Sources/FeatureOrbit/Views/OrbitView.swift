import SwiftUI
import OrreryBridge
import OrreryUI

public struct OrbitActions {
    public var open: (SessionRef) -> Void
    public var viewChanges: (SessionRef) -> Void
    public var menu: (SessionRef) -> [MenuEntry]
    public var rename: (SessionRef, String?) -> Void
    public var togglePin: (SessionRef) -> Void
    public var stop: (SessionRef) -> Void
    public var dismiss: (SessionRef) -> Void
    public var note: (SessionRef) -> Void
    public var snooze: (SessionRef, Int?) -> Void
    public var openWorkspace: () -> Void = {}
    public var jump: (SessionRef) -> Bool = { _ in false }
    public var openFile: (SessionRef, SensitiveHit) -> Void = { _, _ in }
    public var ignoreSensitive: (SessionRef, SensitiveHit) -> Void = { _, _ in }

    public init(
        open: @escaping (SessionRef) -> Void, viewChanges: @escaping (SessionRef) -> Void, menu: @escaping (SessionRef) -> [MenuEntry],
        rename: @escaping (SessionRef, String?) -> Void, togglePin: @escaping (SessionRef) -> Void,
        stop: @escaping (SessionRef) -> Void, dismiss: @escaping (SessionRef) -> Void,
        note: @escaping (SessionRef) -> Void = { _ in }, snooze: @escaping (SessionRef, Int?) -> Void = { _, _ in },
        openWorkspace: @escaping () -> Void = {}, jump: @escaping (SessionRef) -> Bool = { _ in false },
        openFile: @escaping (SessionRef, SensitiveHit) -> Void = { _, _ in },
        ignoreSensitive: @escaping (SessionRef, SensitiveHit) -> Void = { _, _ in }
    ) {
        self.openFile = openFile
        self.ignoreSensitive = ignoreSensitive
        self.openWorkspace = openWorkspace
        self.jump = jump
        self.note = note
        self.snooze = snooze
        self.open = open
        self.viewChanges = viewChanges
        self.menu = menu
        self.rename = rename
        self.togglePin = togglePin
        self.stop = stop
        self.dismiss = dismiss
    }
}

public struct OrbitView: View {
    @Bindable var model: OrbitModel
    let actions: OrbitActions
    let loading: Bool
    let stale: Bool

    public init(model: OrbitModel, actions: OrbitActions, loading: Bool, stale: Bool = false) {
        self.model = model
        self.actions = actions
        self.loading = loading
        self.stale = stale
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.orbit, title: L.s("orbit.title")) {
                summary
                Spacer(minLength: Space.md)
                Segmented([(OrbitLayout.board, L.s("orbit.layout.board")), (.grid, L.s("orbit.layout.grid")), (.list, L.s("orbit.layout.list"))], selection: $model.layout)
                if model.layout != .board {
                    Segmented([(OrbitGrouping.status, L.s("orbit.group.status")), (.project, L.s("orbit.group.project")), (.agent, L.s("orbit.group.agent"))], selection: $model.grouping)
                }
            }
            OrbitFilterBar(model: model)
            HStack(spacing: 0) {
                content.frame(maxWidth: .infinity, maxHeight: .infinity).opacity(stale && !model.cards.isEmpty ? 0.9 : 1)
                if let detail = model.detail {
                    SessionDetailView(detail: detail, model: model, actions: actions)
                        .frame(width: Size.detailPanel)
                        .hairline(.leading)
                }
            }
            .overlay(alignment: .bottom) {
                if let notice = model.notice { OrbitNoticeView(notice: notice).padding(Space.lg).transition(.opacity) }
            }
            .animation(.easeOut(duration: 0.15), value: model.notice)
            CommandPanelView(model: model, actions: actions)
        }
        .elevation(.raised, surface: .surface)
    }

    @ViewBuilder private var summary: some View {
        let c = model.counts
        HStack(spacing: Space.md) {
            KitText(L.f("orbit.summary.running", c.running), .small, tone: .secondary)
            if c.needs > 0 {
                ToneChip(L.f("orbit.summary.needs", c.needs), icon: .waiting, tone: .status(.waiting))
            }
            if c.failed > 0 {
                ToneChip(L.f("orbit.summary.failed", c.failed), icon: .error, tone: .status(.error))
            }
        }
        .accessibilityElement(children: .combine)
    }

    @ViewBuilder private var content: some View {
        if model.cards.isEmpty {
            if loading {
                ShimmerRows(count: 8).padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
            } else {
                EmptyState(.orbit, title: L.s("orbit.empty.title"), message: L.s("orbit.empty.message")) {
                    KitButton(L.s("orbit.empty.openWorkspace"), icon: .openPane, variant: .primary, action: actions.openWorkspace)
                }
            }
        } else if model.sections.isEmpty {
            EmptyState(.search, title: L.s("orbit.noMatch.title"), message: L.s("orbit.noMatch.message")) {
                KitButton(L.s("orbit.filter.clear"), icon: .close) { model.filter = OrbitFilter() }
            }
        } else if model.layout == .board {
            BoardView(model: model, actions: actions)
        } else {
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: Space.xl, pinnedViews: [.sectionHeaders]) {
                    ForEach(model.sections) { section in
                        Section {
                            sectionBody(section)
                        } header: {
                            OrbitSectionHeader(section: section)
                        }
                    }
                }
                .padding(.horizontal, Space.xxl)
                .padding(.bottom, Space.xl)
            }
            .onHover { model.holding = $0 }
        }
    }

    @ViewBuilder private func sectionBody(_ section: OrbitSection) -> some View {
        switch model.layout {
        case .grid:
            KitGrid(section.cards, minWidth: Size.orbitCard) { card in
                OrbitCardView(card: card, selected: model.selected == card.ref, renaming: model.renaming == card.ref, model: model, actions: actions)
            }
        case .list, .board:
            LazyVStack(alignment: .leading, spacing: Space.xxs) {
                ForEach(section.cards) { card in
                    OrbitRowView(card: card, selected: model.selected == card.ref, model: model, actions: actions)
                }
            }
        }
    }
}

struct OrbitSectionHeader: View {
    let section: OrbitSection

    var body: some View {
        HStack(spacing: Space.sm) {
            if let b = section.bucket {
                StatusIcon(b.icon, size: .sm)
                KitText(L.s("orbit.bucket.\(b.rawValue)"), .smallStrong, tone: b == .needs ? .status(.waiting) : .secondary)
            } else if let p = section.provider {
                KitIcon(Icon.provider(p), size: .sm, tone: p.tone)
                KitText(L.s("launch.agent.\(p.rawValue)"), .smallStrong, tone: .secondary)
                if section.needs > 0 { ToneChip(L.f("orbit.summary.needs", section.needs), icon: .waiting, tone: .status(.waiting)) }
            } else {
                KitIcon(.folder, size: .sm, tone: .tertiary)
                KitText(section.title, .smallStrong, tone: .secondary)
                if section.needs > 0 { ToneChip(L.f("orbit.summary.needs", section.needs), icon: .waiting, tone: .status(.waiting)) }
            }
            KitText(String(section.cards.count), .small, tone: .tertiary)
            Spacer(minLength: 0)
        }
        .padding(.vertical, Space.sm)
        .frame(maxWidth: .infinity, alignment: .leading)
        .kitSurface(.surface)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}

struct OrbitFilterBar: View {
    @Bindable var model: OrbitModel

    var body: some View {
        let c = model.counts
        HStack(spacing: Space.sm) {
            KitTextField(L.s("orbit.search"), text: $model.filter.query, icon: .search)
                .frame(width: Size.findField)
            FilterChip(L.s("orbit.filter.all"), count: c.total, selected: model.filter.bucket == nil) { model.filter.bucket = nil }
            ForEach(OrbitBucket.allCases, id: \.self) { b in
                FilterChip(L.s("orbit.bucket.\(b.rawValue)"), count: c.buckets[b] ?? 0, icon: Icon.status(b.icon), selected: model.filter.bucket == b) {
                    model.filter.bucket = model.filter.bucket == b ? nil : b
                }
            }
            Spacer(minLength: Space.sm)
            if model.projectFilterOn {
                KitMenuButton(viewTitle, icon: .project, variant: .ghost, entries: projectEntries)
            }
            KitMenuButton(providerTitle, icon: .model, variant: .ghost, entries: providerEntries)
            if model.machines.count > 1 {
                KitMenuButton(machineTitle, icon: .hosts, variant: .ghost, entries: machineEntries)
            }
        }
        .padding(.horizontal, Space.xxl)
        .padding(.vertical, Space.md)
    }

    private var viewTitle: String {
        let group = L.s("orbit.group.status")
        guard let p = model.filter.project else { return L.f("orbit.view.group", group) }
        return L.f("orbit.view.label", group, p)
    }

    private var projectEntries: [MenuEntry] {
        [MenuEntry(id: "all", title: L.s("orbit.filter.anyProject"), icon: model.filter.project == nil ? .done : .folder) { model.filter.project = nil }]
            + model.projects.map { name in
                MenuEntry(id: "project-\(name)", title: name, icon: model.filter.project == name ? .done : .folder) { model.filter.project = name }
            }
    }

    private var providerTitle: String {
        model.filter.provider.map { L.s("launch.agent.\($0.rawValue)") } ?? L.s("orbit.filter.anyAgent")
    }

    private var providerEntries: [MenuEntry] {
        [MenuEntry(id: "any", title: L.s("orbit.filter.anyAgent"), icon: .sessions) { model.filter.provider = nil }]
            + [Provider.claude, .codex, .deepseek].map { p in
                MenuEntry(id: p.rawValue, title: L.s("launch.agent.\(p.rawValue)"), icon: Icon.provider(p)) { model.filter.provider = p }
            }
    }

    private var machineTitle: String {
        model.filter.machine.flatMap { id in model.machines.first { $0.id == id }?.name } ?? L.s("orbit.filter.anyMachine")
    }

    private var machineEntries: [MenuEntry] {
        [MenuEntry(id: "any", title: L.s("orbit.filter.anyMachine"), icon: .hosts) { model.filter.machine = nil }]
            + model.machines.map { m in MenuEntry(id: m.id, title: m.name, icon: .hosts) { model.filter.machine = m.id } }
    }
}
