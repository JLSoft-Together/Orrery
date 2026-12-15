import SwiftUI
import OrreryBridge
import OrreryUI

public struct RailView: View {
    let model: RailModel
    let selectedSession: String?
    let loading: Bool
    let actions: RailActions

    public init(model: RailModel, selectedSession: String?, loading: Bool, actions: RailActions) {
        self.model = model
        self.selectedSession = selectedSession
        self.loading = loading
        self.actions = actions
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            appRow(.search, L.s("rail.search"), action: actions.search) { KeyHint(CommandId.palette.shortcut!) }
            appRow(.inbox, L.s("rail.needsYou"), action: actions.inbox) {
                if model.tree.waitingCount > 0 { CountBadge(model.tree.waitingCount) }
            }
            appRow(.tasks, L.s("rail.tasks"), action: {}) {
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

    @ViewBuilder private var tree: some View {
        if model.rows.isEmpty {
            if loading {
                ShimmerRows()
            } else {
                EmptyState(.folder, title: L.s("rail.empty.title"), message: L.s("rail.empty.message"))
            }
        } else {
            KitList(model.rows) { row in
                RailRowView(row: row, selected: row.isSession && row.sessionId == selectedSession) {
                    if let id = row.sessionId, row.isSession {
                        actions.openSession(id)
                    } else if row.foldable {
                        model.toggle(row.id)
                    } else if let id = row.sessionId {
                        actions.openSession(id)
                    }
                } onFold: {
                    model.toggle(row.id)
                }
            }
            .frame(maxHeight: .infinity)
        }
    }

    private func appRow<Trailing: View>(_ icon: Icon, _ title: String, action: @escaping () -> Void, @ViewBuilder trailing: () -> Trailing) -> some View {
        ListRow(title, strong: true, onTap: action) {
            KitIcon(icon, size: .md, tone: .secondary)
        } trailing: {
            trailing()
        }
    }
}

extension RailRow {
    var isSession: Bool {
        if case .session = kind { return true }
        return false
    }
}
