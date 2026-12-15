import SwiftUI
import OrreryBridge
import OrreryUI

public struct RailView: View {
    let model: RailModel
    let selectedSession: SessionRef?
    let inboxSelected: Bool
    let orbitSelected: Bool
    let loading: Bool
    let actions: RailActions

    public init(model: RailModel, selectedSession: SessionRef?, inboxSelected: Bool, orbitSelected: Bool = false, loading: Bool, actions: RailActions) {
        self.model = model
        self.selectedSession = selectedSession
        self.inboxSelected = inboxSelected
        self.orbitSelected = orbitSelected
        self.loading = loading
        self.actions = actions
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            appRow(.search, L.s("rail.search"), action: actions.search) { KeyHint(CommandId.jump.shortcut!) }
            appRow(.inbox, L.s("rail.needsYou"), selected: inboxSelected, action: actions.inbox) {
                if model.tree.waitingCount > 0 { CountBadge(model.tree.waitingCount) }
            }
            appRow(.orbit, L.s("rail.orbit"), selected: orbitSelected, action: actions.orbit) {
                KeyHint(CommandId.orbit.shortcut!)
            }
            appRow(.tasks, L.s("rail.tasks"), action: actions.orbit) {
                KitText("\(model.tree.taskCount)", .small, tone: .tertiary)
            }
            SectionLabel(L.s("rail.projects"))
            tree
            Hairline().padding(.vertical, Space.xs)
            appRow(.settings, L.s("rail.settings"), action: actions.settings) { EmptyView() }
            appRow(.help, L.s("rail.help"), action: actions.help) { EmptyView() }
        }
        .padding(Space.md)
        .frame(width: Size.rail)
        .frame(maxHeight: .infinity, alignment: .top)
        .kitSurface(.chrome)
    }

    private var pageSelected: Bool { inboxSelected || orbitSelected }

    @ViewBuilder private var tree: some View {
        if model.rows.isEmpty {
            if loading {
                ShimmerRows()
            } else {
                EmptyState(.folder, title: L.s("rail.empty.title"), message: L.s("rail.empty.message"))
            }
        } else {
            KitList(model.rows) { row in
                RailRowView(row: row, selected: !pageSelected && row.isSession && row.session == selectedSession, model: model, actions: actions) {
                    if let ref = row.session, row.isSession {
                        actions.openSession(ref)
                    } else if row.foldable {
                        model.toggle(row.id)
                    } else if let ref = row.session {
                        actions.openSession(ref)
                    }
                } onFold: {
                    model.toggle(row.id)
                }
            }
            .frame(maxHeight: .infinity)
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
