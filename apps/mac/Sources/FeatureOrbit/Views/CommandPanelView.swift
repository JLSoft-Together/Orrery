import SwiftUI
import OrreryBridge
import OrreryUI

struct CommandPanelView: View {
    @Bindable var model: OrbitModel
    let actions: OrbitActions

    var body: some View {
        let rows = model.commands
        if !rows.isEmpty {
            VStack(spacing: 0) {
                bar(rows)
                if model.commandsOpen {
                    ScrollView(.vertical) {
                        LazyVStack(alignment: .leading, spacing: 0) {
                            ForEach(rows) { CommandRowView(row: $0, open: actions.open) }
                        }
                    }
                    .frame(maxHeight: Size.commandPanel)
                    .hairline(.top)
                }
            }
            .kitSurface(.surface)
            .hairline(.top)
        }
    }

    private func bar(_ rows: [CommandRow]) -> some View {
        Button { model.commandsOpen.toggle() } label: {
            HStack(spacing: Space.sm) {
                KitIcon(.command, size: .sm, tone: .secondary)
                KitText(L.f("commands.running", rows.count), .smallStrong, tone: .secondary)
                if let longest = CommandRows.longest(rows) {
                    KitText(L.s("commands.longest"), .small, tone: .tertiary)
                    KitText(longest.command, .monoSmall, tone: .secondary, truncation: .middle)
                    AgeText(longest.startedAt)
                }
                Spacer(minLength: Space.sm)
                KeyHint(CommandId.commandPanel.shortcut!)
                KitIcon(.chevronDown, size: .xs, tone: .tertiary).rotationEffect(.degrees(model.commandsOpen ? 0 : 180))
            }
            .padding(.horizontal, Space.xxl)
            .frame(height: Size.commandBar)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .accessibilityLabel(L.f("commands.running", rows.count))
        .accessibilityValue(L.s(model.commandsOpen ? "commands.open" : "commands.closed"))
    }
}

struct CommandRowView: View {
    let row: CommandRow
    let open: (SessionRef) -> Void

    var body: some View {
        HStack(spacing: Space.md) {
            if row.waiting {
                StatusIcon(.waiting, size: .sm)
                KitText(L.s(SessionStatus.waiting.labelKey), .small, tone: .status(.waiting))
            } else {
                StatusIcon(.working, size: .sm)
            }
            KitText(row.title, .small, tone: .primary).frame(width: Size.commandColumn, alignment: .leading)
            KitText(row.command, .monoSmall, tone: .secondary, truncation: .middle).frame(maxWidth: .infinity, alignment: .leading)
            Tag(row.tool, mono: true)
            if row.subagent { Tag(L.s("commands.subagent")) }
            AgeText(row.startedAt).frame(minWidth: Space.x5, alignment: .trailing)
            IconButton(.openPane, label: L.s("orbit.action.open"), size: .sm) { open(row.ref) }
        }
        .padding(.horizontal, Space.xxl)
        .frame(height: Size.row)
        .kitSurface(row.waiting ? .hover : .clear)
        .accessibilityElement(children: .combine)
    }
}
