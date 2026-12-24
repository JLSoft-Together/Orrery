import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

public struct RailView: View {
    let model: RailModel
    let selectedSession: SessionRef?
    let inboxSelected: Bool
    let orbitSelected: Bool
    let loading: Bool
    let actions: RailActions
    let mask: (String) -> String
    let showsPages: Bool
    let orbitEnabled: Bool
    @State private var railHeight: CGFloat = 0
    @State private var cardHeight: CGFloat = 0
    @State private var searchOpen = false

    public init(
        model: RailModel, selectedSession: SessionRef?, inboxSelected: Bool, orbitSelected: Bool = false, loading: Bool,
        actions: RailActions, mask: @escaping (String) -> String = { $0 }, showsPages: Bool = true, orbitEnabled: Bool = CommandId.orbitEnabled
    ) {
        self.orbitEnabled = orbitEnabled
        self.mask = mask
        self.showsPages = showsPages
        self.model = model
        self.selectedSession = selectedSession
        self.inboxSelected = inboxSelected
        self.orbitSelected = orbitSelected
        self.loading = loading
        self.actions = actions
    }

    public var body: some View {
        let mode = model.mode
        VStack(alignment: .leading, spacing: Space.xxs) {
            if mode == .icons { iconApps } else { apps(mode) }
            if mode != .icons { filterField }
            if mode == .full { projectsHead }
            if mode != .icons, model.selection.count > 1 { selectionBar }
            tree(mode)
            if showsPages {
                Hairline().padding(.vertical, Space.xs)
                if mode == .icons { iconFooter } else { footer }
            }
        }
        .padding(mode == .icons ? Space.sm : Space.md)
        .frame(width: model.width)
        .frame(maxHeight: .infinity, alignment: .top)
        .kitSurface(.chrome)
        .coordinateSpace(.named(RailSpace.name))
        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { railHeight = $0 }
        .focusable()
        .focusEffectDisabled()
        .onKeyPress(phases: .down) { press in RailKeys.handle(press, model: model, selected: selectedSession, actions: actions) }
        .overlay(alignment: .trailing) {
            SplitDivider { model.resize(by: $0) } onReset: { model.resetWidth() }
                .offset(x: DividerLook.hit / 2)
        }
        .overlay(alignment: .topLeading) { peekCard(mode) }
    }

    @ViewBuilder private func peekCard(_ mode: RailWidthMode) -> some View {
        if mode != .icons, let peek = model.peek {
            RailPeekCard(peek: peek, mask: mask) {
                model.hidePeek()
                actions.openSession(peek.ref)
            } hover: { model.cardHover(inside: $0) }
                .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { cardHeight = $0 }
                .offset(x: model.width + Space.xs, y: clampedY(model.peekY))
        }
    }

    private func clampedY(_ y: CGFloat) -> CGFloat {
        max(0, min(y, railHeight - cardHeight))
    }

    private var pageSelected: Bool { inboxSelected || orbitSelected }

    private var projectsHead: some View {
        HStack(spacing: Space.sm) {
            SectionLabel(L.s("rail.projects"))
            Spacer(minLength: 0)
            IconButton(.plus, label: L.s("rail.project.add"), size: .sm, id: "rail-add-project", action: actions.addProject)
                .help(L.s("rail.project.add"))
                .padding(.trailing, Space.md)
        }
    }

    private var selectionBar: some View {
        HStack {
            KitText(L.f("rail.selected", model.selection.count), .smallStrong, tone: .secondary)
            Spacer(minLength: Space.sm)
            KitButton(L.s("rail.clear"), variant: .ghost) { model.clearSelection() }
        }
        .padding(.horizontal, Space.md)
    }

    private func apps(_ mode: RailWidthMode) -> some View {
        let compact = mode == .compact
        return VStack(alignment: .leading, spacing: Space.xxs) {
            appRow(.search, L.s("rail.search"), action: actions.search) { if !compact { KeyHint(CommandId.jump.shortcut!) } }
            if showsPages { pageRows(compact) }
        }
    }

    @ViewBuilder private func pageRows(_ compact: Bool) -> some View {
        appRow(.inbox, L.s("rail.needsYou"), selected: inboxSelected, action: actions.inbox) {
            if model.tree.waitingCount > 0 { CountBadge(model.tree.waitingCount) }
        }
        if orbitEnabled {
            appRow(.orbit, L.s("rail.orbit"), selected: orbitSelected, action: actions.orbit) {
                if !compact { KeyHint(CommandId.orbit.shortcut!) }
            }
            appRow(.tasks, L.s("rail.tasks"), action: actions.orbit) {
                KitText(String(model.tree.taskCount), .small, tone: .tertiary)
            }
        }
    }

    private var footer: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            appRow(.settings, L.s("rail.settings"), action: actions.settings) { EmptyView() }
            appRow(.help, L.s("rail.help"), action: actions.help) { EmptyView() }
        }
    }

    private var iconApps: some View {
        VStack(spacing: Space.xxs) {
            iconApp(.search, L.s("rail.search"), action: { searchOpen = true })
                .popover(isPresented: $searchOpen, arrowEdge: .trailing) { RailSearchPop(model: model, actions: actions) { searchOpen = false } }
            if showsPages {
                iconApp(.inbox, L.s("rail.needsYou"), selected: inboxSelected, action: actions.inbox, count: model.tree.waitingCount)
                if orbitEnabled {
                    iconApp(.orbit, L.s("rail.orbit"), selected: orbitSelected, action: actions.orbit)
                    iconApp(.tasks, L.s("rail.tasks"), action: actions.orbit)
                }
            }
        }
    }

    private var iconFooter: some View {
        VStack(spacing: Space.xxs) {
            iconApp(.settings, L.s("rail.settings"), action: actions.settings)
            iconApp(.help, L.s("rail.help"), action: actions.help)
        }
    }

    private func iconApp(_ icon: Icon, _ title: String, selected: Bool = false, action: @escaping () -> Void, count: Int = 0) -> some View {
        RailIconButton(title: title, selected: selected, action: action) {
            KitIcon(icon, size: .lg, tone: selected ? .primary : .secondary)
        } badge: {
            if count > 0 { CountBadge(count) }
        }
    }

    private var filterField: some View {
        KitTextField(L.s("rail.filter.placeholder"), text: Binding(get: { model.filterDraft }, set: { model.setFilterDraft($0) }), icon: .search, autoFocus: model.filterFocus > 0, id: "rail.filter") { key in
            switch key {
            case .cancel:
                model.clearFilter()
                return true
            case .down, .submit:
                model.moveSelection(.first, extend: false, fallback: nil)
                if let ref = model.selection.cursor, key == .submit { actions.openSession(ref) }
                return true
            default:
                return false
            }
        }
        .id(model.filterFocus)
        .padding(.horizontal, Space.md)
        .frame(height: Size.row)
    }

    @ViewBuilder private func tree(_ mode: RailWidthMode) -> some View {
        if model.rows.isEmpty {
            if loading {
                ShimmerRows()
            } else if model.filtering, mode != .icons {
                VStack(spacing: Space.md) {
                    EmptyState(.search, title: L.s("rail.filter.none"), message: model.filter)
                    KitButton(L.s("rail.filter.palette"), variant: .ghost) { model.clearFilter(); actions.search() }
                }
            } else if mode != .icons {
                EmptyState(.folder, title: L.s("rail.empty.title"), message: L.s("rail.empty.message"))
            }
        } else if mode == .icons {
            KitList(model.iconRows) { row in
                RailIconTreeRow(row: row, selected: !pageSelected && row.session != nil && row.session == selectedSession) {
                    if let ref = row.session { actions.openSession(ref) } else { model.toggle(row.id) }
                }
            }
            .frame(maxHeight: .infinity)
        } else {
            let bulk = model.bulkRefs
            KitList(model.rows) { row in
                RailRowView(
                    row: row, selected: isSelected(row), bulk: bulk, mode: mode, model: model, actions: actions,
                    onTap: { tap(row) }, onFold: { model.toggle(row.id) }
                )
            }
            .frame(maxHeight: .infinity)
        }
    }

    private func isSelected(_ row: RailRow) -> Bool {
        guard row.isSession, let ref = row.session else { return false }
        return model.selection.contains(ref) || (!pageSelected && ref == selectedSession)
    }

    private func tap(_ row: RailRow) {
        model.hidePeek()
        if row.isSession, let ref = row.session {
            let flags = NSEvent.modifierFlags
            if flags.contains(.command) {
                model.toggleSelect(ref)
            } else if flags.contains(.shift) {
                model.rangeSelect(ref)
            } else {
                model.clearSelection()
                actions.openSession(ref)
            }
        } else if row.foldable {
            model.toggle(row.id)
        } else if let ref = row.session {
            actions.openSession(ref)
        }
    }

    private func appRow<Trailing: View>(_ icon: Icon, _ title: String, selected: Bool = false, action: @escaping () -> Void, @ViewBuilder trailing: () -> Trailing) -> some View {
        ListRow(title, selected: selected, strong: true, onTap: action) {
            KitIcon(icon, size: .md, tone: .secondary)
        } trailing: {
            trailing()
        }
        .kitID("row", "rail-\(String(describing: icon))")
    }
}
