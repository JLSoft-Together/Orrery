import SwiftUI
import OrreryBridge
import OrreryUI

struct RailRowView: View {
    let row: RailRow
    let selected: Bool
    let bulk: [SessionRef]
    let mode: RailWidthMode
    @Bindable var model: RailModel
    let actions: RailActions
    let onTap: () -> Void
    let onFold: () -> Void
    @State private var hovering = false

    var body: some View {
        if let ref = row.session, row.isSession, model.rename.ref == ref {
            InlineRenameField(L.s("orbit.rename.placeholder"), text: $model.rename.draft, commit: commit, cancel: { model.rename.cancel() })
                .padding(.leading, CGFloat(row.depth) * Space.treeIndent + Size.foldSlot)
        } else if row.isSession {
            listRow.kitContextMenu(menu).modifier(RailSessionInteractions(row: row, model: model, actions: actions))
                .onHover { hovering = $0 }
                .accessibilityActions {
                    if let ref = external { Button(L.s("adopt.open")) { actions.adopt(ref) } }
                }
        } else if case .project = row.kind {
            listRow.kitContextMenu(menu).modifier(RailProjectInteractions(row: row, model: model))
        } else {
            listRow.kitContextMenu(menu)
        }
    }

    private var menu: [MenuEntry] {
        switch row.kind {
        case .machine: return row.machine.map(actions.machineMenu) ?? []
        case .worktree: return actions.worktreeMenu(row)
        default: break
        }
        guard let ref = row.session else { return [] }
        switch row.kind {
        case .session:
            if bulk.count > 1, bulk.contains(ref) { return actions.bulkMenu(bulk) }
            return actions.sessionMenu(ref)
        case .project: return actions.projectMenu(ref)
        default: return []
        }
    }

    private func commit() {
        if let (ref, alias) = model.endRename() { actions.rename(ref, alias) }
    }

    private var full: Bool { mode == .full }

    private var external: SessionRef? {
        guard row.isSession, let ref = row.session, ref.isLocal, model.external.contains(ref.id) else { return nil }
        return ref
    }

    private var waitingStatus: Bool {
        if case .session(let status, _, _, _, _) = row.kind { return status == .waiting }
        return false
    }

    private var adoptButton: Bool { external != nil && (hovering || waitingStatus) }

    private var rowStyle: ListRowStyle {
        switch row.kind {
        case .machine: .railHost
        case .project: .railProject
        case .worktree: full ? .railWorktree : .railProject
        case .session, .agent: .railAgent
        }
    }

    private var worktreeMeta: String? {
        guard full, case .worktree(let count, let linked) = row.kind else { return nil }
        let sessions = L.f(count == 1 ? "rail.worktree.session" : "rail.worktree.sessions", count)
        return linked ? L.f("rail.worktree.meta", sessions, L.s("rail.worktree")) : sessions
    }

    private var listRow: some View {
        ListRow(
            row.title, depth: row.depth, fold: row.foldable ? row.expanded : nil, selected: selected,
            strong: row.depth < 2, style: rowStyle, onTap: onTap, onFold: onFold
        ) {
            leading
        } extra: {
            if full, let model = row.model { Tag(model) }
        } trailing: {
            trailing
        }
        .subtitle(worktreeMeta)
    }

    @ViewBuilder private var leading: some View {
        switch row.kind {
        case .machine(let reach, _, _, _):
            MachineDot(reach)
        case .project:
            KitIcon(.folder, size: .md, tone: .tertiary)
        case .worktree:
            KitIcon(.branch, size: .sm, tone: .tertiary)
        case .session(let status, let provider, _, _, _):
            StatusIcon(status)
            KitIcon(Icon.provider(provider), size: .sm, tone: provider.tone).accessibilityLabel(provider.rawValue)
        case .agent(let status, _, _):
            StatusIcon(status, size: .sm)
        }
    }

    private var externalMark: some View {
        KitIcon(.command, size: .sm, tone: .secondary)
            .help(L.s("adopt.tag"))
            .accessibilityLabel(L.s("adopt.tag"))
    }

    @ViewBuilder private var trailing: some View {
        switch row.kind {
        case .machine(let reach, let count, let role, let local):
            if full, local { Tag(L.s("machine.tag.local")) }
            if full, let role { RoleBadge(role) }
            if reach != .online { KitText(L.s(reach.labelKey), .small, tone: .tertiary) }
            if full { KitText(String(count), .small, tone: .tertiary) }
        case .project(let count):
            if row.marked { KitIcon(.star, size: .sm, tone: .accent).accessibilityLabel(L.s("rail.starred")) }
            if full { KitText(String(count), .small, tone: .tertiary) }
        case .worktree:
            EmptyView()
        case .session(_, _, _, let since, _):
            if full, row.snoozed { KitIcon(.snooze, size: .sm, tone: .tertiary).accessibilityLabel(L.s("rail.snoozed")) }
            if full, row.noted { KitIcon(.comment, size: .sm, tone: .tertiary).accessibilityLabel(L.s("rail.noted")) }
            if row.marked { KitIcon(.pin, size: .sm, tone: .accent).accessibilityLabel(L.s("orbit.pinned")) }
            if external != nil, !adoptButton { externalMark }
            if let ref = external, adoptButton {
                IconButton(.jump, label: L.s("adopt.open"), size: .sm, id: "rail-adopt-\(row.id)") { actions.adopt(ref) }
                    .help(L.s("adopt.tip"))
            }
            if !adoptButton { AgeText(since).frame(minWidth: Space.x4, alignment: .trailing) }
        case .agent:
            EmptyView()
        }
    }
}
