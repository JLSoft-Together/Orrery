import SwiftUI
import OrreryBridge
import OrreryUI

struct RailRowView: View {
    let row: RailRow
    let selected: Bool
    let onTap: () -> Void
    let onFold: () -> Void

    var body: some View {
        ListRow(
            row.title, depth: row.depth, fold: row.foldable ? row.expanded : nil, selected: selected,
            strong: row.depth < 2, onTap: onTap, onFold: onFold
        ) {
            leading
        } trailing: {
            trailing
        }
    }

    @ViewBuilder private var leading: some View {
        switch row.kind {
        case .machine(let online, _, _):
            StatusDot(on: online, label: L.s(online ? "rail.machine.online" : "rail.machine.offline"))
        case .project:
            KitIcon(.folder, size: .md, tone: .tertiary)
        case .branch:
            KitIcon(.branch, size: .sm, tone: .tertiary)
        case .session(let status, let provider, _, _, _):
            StatusIcon(status)
            KitIcon(Icon.provider(provider), size: .sm, tone: provider.tone).accessibilityLabel(provider.rawValue)
        case .agent(let status, _, _):
            StatusIcon(status, size: .sm)
        }
    }

    @ViewBuilder private var trailing: some View {
        switch row.kind {
        case .machine(_, let count, let role):
            if let role { Tag(role) }
            KitText("\(count)", .small, tone: .tertiary)
        case .project(let count), .branch(let count):
            KitText("\(count)", .small, tone: .tertiary)
        case .session(_, _, let model, let age, _):
            if let model { Tag(model) }
            KitText(age, .small, tone: .tertiary).frame(minWidth: Space.x4, alignment: .trailing)
        case .agent(_, let model, _):
            if let model { Tag(model) }
        }
    }
}
