import SwiftUI
import OrreryBridge
import OrreryUI

enum ChangesRowStyle {
    static func icon(_ kind: GitChangeKind) -> Icon {
        switch kind {
        case .modified: .rename
        case .added, .untracked: .plus
        case .deleted: .minus
        case .renamed: .jump
        case .conflicted: .error
        case .typeChanged: .diff
        }
    }

    static func fill(selected: Bool, hovering: Bool, base: RGBA) -> RGBA {
        if selected { return base.with(alpha: base.a * Dim.Changes.selected) }
        if hovering { return base.with(alpha: base.a * Dim.Changes.hover) }
        return base.with(alpha: 0)
    }

    static func stageBadge(_ state: GitStageState) -> (key: String, tone: Tone)? {
        switch state {
        case .staged: ("git.stage.staged", .accent)
        case .partial: ("git.stage.partial", .tertiary)
        case .unstaged: nil
        }
    }

    static func stageActionKey(_ state: GitStageState) -> String {
        state == .staged ? "git.unstage.file" : "git.stage.file"
    }

    static func counts(_ s: GitNumstat?) -> (added: String?, removed: String?) {
        guard let s else { return (nil, nil) }
        return (s.added > 0 ? "+\(s.added)" : nil, s.removed > 0 ? "-\(s.removed)" : nil)
    }

    static func split(_ path: String) -> (name: String, dir: String) {
        ((path as NSString).lastPathComponent, (path as NSString).deletingLastPathComponent)
    }
}

struct ChangesFileRow: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let file: GitFileChange
    let stat: GitNumstat?
    let selected: Bool
    let busy: Bool
    let onSelect: () -> Void
    let onToggleStage: () -> Void

    var body: some View {
        let p = theme.palette
        let parts = ChangesRowStyle.split(file.path)
        let tone = ChangesModel.tone(file.kind)
        let counts = ChangesRowStyle.counts(stat)
        HStack(spacing: Dim.Changes.rowGap) {
            KitIcon(ChangesRowStyle.icon(file.kind), size: .lg, tone: tone)
            KitText(parts.name, .small, tone: selected ? .primary : .secondary, truncation: .middle)
                .layoutPriority(1)
            if !parts.dir.isEmpty {
                Text(parts.dir)
                    .kitFont(size: Dim.Changes.dirText)
                    .foregroundStyle(p.ink3.color)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            Spacer(minLength: Dim.Changes.rowGap)
            if let a = counts.added { Text(a).kitFont(.tiny, mono: true).foregroundStyle(p.done.color) }
            if let r = counts.removed { Text(r).kitFont(.tiny, mono: true).foregroundStyle(p.error.color) }
            if let badge = ChangesRowStyle.stageBadge(file.stageState) { Tag(L.s(badge.key), tone: badge.tone) }
            if hovering || selected {
                IconButton(file.stageState == .staged ? .unstage : .stage, label: L.s(ChangesRowStyle.stageActionKey(file.stageState)), size: .md) { onToggleStage() }
                    .disabled(busy)
            }
            Text(file.kind.letter)
                .kitFont(.tinyStrong, mono: true)
                .foregroundStyle(tone.rgba(p).color)
                .frame(width: Dim.Changes.markWidth)
                .accessibilityLabel(L.s("git.kind.\(file.kind.rawValue)") + ", " + L.s("git.stage.\(file.stageState.rawValue)"))
        }
        .padding(.leading, Dim.Changes.dirIndent)
        .padding(.trailing, Dim.Changes.rowPadRight)
        .frame(height: Dim.Changes.row)
        .background(ChangesRowStyle.fill(selected: selected, hovering: hovering, base: p.selected).color)
        .contentShape(Rectangle())
        .onTapGesture(perform: onSelect)
        .onHover { hovering = $0 }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(file.path)
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { onSelect() }
        .accessibilityAction(named: Text(L.s(ChangesRowStyle.stageActionKey(file.stageState)))) { if !busy { onToggleStage() } }
        .help(file.oldPath.map { "\($0) -> \(file.path)" } ?? file.path)
    }
}
