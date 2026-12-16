import SwiftUI
import OrreryBridge
import OrreryUI

struct OrbitCardView: View {
    let card: OrbitCard
    let selected: Bool
    let renaming: Bool
    @Bindable var model: OrbitModel
    let actions: OrbitActions
    @State private var hovering = false

    var body: some View {
        Card(tint: card.needsOwner ? .status(.waiting) : card.failed ? .status(.error) : nil,
             outline: card.needsOwner ? .status(.waiting) : card.failed ? .status(.error) : nil,
             selected: selected, spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                MonogramView(project: card.project, ended: card.bucket == .ended)
                KitIcon(Icon.provider(card.provider), size: .sm, tone: card.provider.tone)
                    .accessibilityLabel(L.s("launch.agent.\(card.provider.rawValue)"))
                if renaming {
                    InlineRenameField(L.s("orbit.rename.placeholder"), text: $model.rename.draft, commit: commitRename, cancel: { model.cancelRename() })
                } else {
                    KitText(card.title, .bodyStrong)
                        .onTapGesture { if card.isLocal { model.beginRename(card.ref) } else { model.select(card.ref) } }
                        .help(L.s(card.isLocal ? "orbit.rename.hint" : "orbit.rename.remote"))
                }
                Spacer(minLength: Space.xs)
                if card.pinned { KitIcon(.pin, size: .sm, tone: .accent).accessibilityLabel(L.s("orbit.pinned")) }
                AgeText(card.since)
                if hovering || selected { CardMoreButton(entries: actions.menu(card.ref)) }
            }
            HStack(spacing: Space.xs) {
                KitText(card.isLocal ? card.project : "\(card.machine) / \(card.project)", .small, tone: .secondary, truncation: .middle)
                if let b = card.branch { Tag(b, mono: true) }
                if let m = card.model { Tag(m) }
            }
            OrbitStatusLine(card: card)
            if let note = card.note {
                HStack(spacing: Space.xs) {
                    KitIcon(.comment, size: .sm, tone: .tertiary).accessibilityLabel(L.s("note.title"))
                    KitText(note, .small, tone: .secondary)
                }
                .onTapGesture { actions.note(card.ref) }
            }
            HStack(spacing: Space.sm) {
                if !card.subagentEntries.isEmpty {
                    SubagentPopoverButton(entries: card.subagentEntries)
                } else if !card.subagents.isEmpty {
                    StatusDots(card.subagents)
                    KitText(L.f("orbit.subagents", card.subagents.count), .caption, tone: .tertiary)
                }
                Spacer(minLength: 0)
                if let meter = ContextMeter.of(card) {
                    ContextMeterView(meter: meter, hovering: hovering)
                        .help(L.f("orbit.context", Int((meter.fraction * 100).rounded())))
                }
                if let d = card.diff, card.isLocal, hovering || selected {
                    KitText(L.f("board.lastTurn", d.files, d.insertions, d.deletions), .caption, tone: .tertiary).monospacedDigit().fixedSize()
                    KitButton(L.f("orbit.viewChanges", d.files), icon: .diff, variant: .ghost, id: "board-card-diff") { actions.viewChanges(card.ref) }
                }
            }
        }
        .overlay(alignment: .leading) {
            ProviderAccentBar(provider: card.provider).padding(.vertical, Space.md).padding(.leading, Space.xs)
        }
        .contentShape(KitShape.card)
        .onHover { hovering = $0 }
        .onTapGesture { model.select(card.ref) }
        .kitContextMenu(actions.menu(card.ref))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.f("orbit.card.a11y", card.title, L.s(card.status.labelKey)))
    }

    private func commitRename() {
        if let (ref, alias) = model.endRename() { actions.rename(ref, alias) }
    }
}

struct OrbitStatusLine: View {
    let card: OrbitCard

    var body: some View {
        HStack(spacing: Space.xs) {
            StatusIcon(card.status, size: .sm)
            KitText(L.s(card.status.labelKey), .small, tone: .status(card.status))
            if let file = card.file {
                KitIcon(file.access == .edit ? .edit : .read, size: .sm, tone: .secondary)
                    .accessibilityLabel(L.s(file.access == .edit ? "orbit.file.edit" : "orbit.file.read"))
                KitText(file.name, .small, tone: .secondary, truncation: .middle).help(file.path)
            } else if let d = card.detail, !d.isEmpty {
                KitText(d, .small, tone: .secondary)
            }
            AgeText(card.detailSince)
            ClockReader { now in
                if card.snoozed(at: now) {
                    KitIcon(.snooze, size: .sm, tone: .tertiary)
                    KitText(L.f("snooze.until", Format.clock(card.snooze?.untilDate ?? now)), .small, tone: .tertiary)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

struct OrbitRowView: View {
    let card: OrbitCard
    let selected: Bool
    let model: OrbitModel
    let actions: OrbitActions

    var body: some View {
        ListRow(card.title, selected: selected, strong: true, onTap: { model.select(card.ref) }) {
            StatusIcon(card.status)
            KitIcon(Icon.provider(card.provider), size: .sm, tone: card.provider.tone)
        } extra: {
            KitText(L.s(card.status.labelKey), .small, tone: .status(card.status))
            if let d = card.detail, !d.isEmpty { KitText(d, .small, tone: .tertiary) }
            AgeText(card.detailSince)
            KitText(card.isLocal ? card.project : "\(card.machine) / \(card.project)", .small, tone: .tertiary)
            if !card.subagents.isEmpty { StatusDots(card.subagents) }
        } trailing: {
            if card.pinned { KitIcon(.pin, size: .sm, tone: .accent) }
            if let d = card.diff, card.isLocal { Tag("\(d.files)", tone: .status(.done), mono: true) }
            AgeText(card.since)
        }
        .kitContextMenu(actions.menu(card.ref))
    }
}
