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
    @State private var railHeight: CGFloat = 0
    @State private var cardHeight: CGFloat = 0

    public init(model: RailModel, selectedSession: SessionRef?, inboxSelected: Bool, orbitSelected: Bool = false, loading: Bool, actions: RailActions) {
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
            if mode == .full { SectionLabel(L.s("rail.projects")) }
            if mode != .icons, model.selection.count > 1 { selectionBar }
            tree(mode)
            Hairline().padding(.vertical, Space.xs)
            if mode == .icons { iconFooter } else { footer }
        }
        .padding(mode == .icons ? Space.sm : Space.md)
        .frame(width: model.width)
        .frame(maxHeight: .infinity, alignment: .top)
        .kitSurface(.chrome)
        .coordinateSpace(.named(RailSpace.name))
        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { railHeight = $0 }
        .focusable(!model.selection.isEmpty)
        .focusEffectDisabled()
        .onKeyPress(.escape) {
            guard !model.selection.isEmpty else { return .ignored }
            model.clearSelection()
            return .handled
        }
        .overlay(alignment: .trailing) {
            SplitDivider { model.resize(by: $0) } onReset: { model.resetWidth() }
                .offset(x: Size.seamHit / 2)
        }
        .overlay(alignment: .topLeading) { peekCard(mode) }
    }

    @ViewBuilder private func peekCard(_ mode: RailWidthMode) -> some View {
        if mode != .icons, let peek = model.peek {
            RailPeekCard(peek: peek) {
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
            appRow(.inbox, L.s("rail.needsYou"), selected: inboxSelected, action: actions.inbox) {
                if model.tree.waitingCount > 0 { CountBadge(model.tree.waitingCount) }
            }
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
            iconApp(.search, L.s("rail.search"), action: actions.search)
            iconApp(.inbox, L.s("rail.needsYou"), selected: inboxSelected, action: actions.inbox, count: model.tree.waitingCount)
            iconApp(.orbit, L.s("rail.orbit"), selected: orbitSelected, action: actions.orbit)
            iconApp(.tasks, L.s("rail.tasks"), action: actions.orbit)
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

    @ViewBuilder private func tree(_ mode: RailWidthMode) -> some View {
        if model.rows.isEmpty {
            if loading {
                ShimmerRows()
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
    }
}
