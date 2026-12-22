import SwiftUI
import OrreryBridge
import OrreryUI

extension ProjectMonogram {
    static let tones: [Tone] = [.accent, .agentClaude, .agentCodex, .status(.working), .status(.done), .secondary, .tertiary, .primary]

    var paint: Tone { Self.tones[tone % Self.tones.count] }
}

struct MonogramView: View {
    @Environment(ThemeStore.self) private var theme
    let project: String
    let ended: Bool

    var body: some View {
        let m = ProjectMonogram.of(project)
        let p = theme.palette
        let base = m.paint.rgba(p)
        KitText(m.letter, .smallStrong, tone: m.paint)
            .frame(width: Size.control, height: Size.control)
            .shapeChrome(KitShape.tag, fill: ended ? base.with(alpha: 0) : base.with(alpha: 0.18).over(p.surface), stroke: ended ? base.with(alpha: 0.7) : base.with(alpha: 0))
            .accessibilityHidden(true)
    }
}

struct ProviderAccentBar: View {
    @Environment(ThemeStore.self) private var theme
    let provider: Provider

    var body: some View {
        Capsule()
            .fill(provider.tone.rgba(theme.palette).color)
            .frame(width: Space.xs)
            .accessibilityHidden(true)
    }
}

struct ContextMeterView: View {
    let meter: ContextMeter
    let hovering: Bool

    var body: some View {
        let tone: Tone = meter.tone == .over ? .status(.error) : meter.tone == .warn ? .status(.waiting) : .tertiary
        HStack(spacing: Space.xs) {
            if meter.showsLabel || hovering {
                KitText(meter.label, .caption, tone: tone).monospacedDigit().fixedSize()
            }
            Meter(fraction: meter.fraction, tone: tone)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("board.context"))
        .accessibilityValue(meter.label)
    }
}

struct SubagentPopoverButton: View {
    let entries: [SubagentEntry]
    @State private var open = false

    var body: some View {
        Button { open.toggle() } label: {
            HStack(spacing: Space.xs) {
                StatusDots(entries.map(\.status))
                KitText(L.f("orbit.subagents", entries.count), .caption, tone: .tertiary)
            }
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .kitID("board", "subagents")
        .accessibilityLabel(L.f("orbit.subagents", entries.count))
        .popover(isPresented: $open, arrowEdge: .bottom) { SubagentList(entries: entries) }
    }
}

struct SubagentList: View {
    let entries: [SubagentEntry]

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitText(L.f("board.subagents.title", entries.count), .smallStrong)
            ForEach(entries) { e in
                HStack(spacing: Space.sm) {
                    StatusIcon(e.status, size: .sm)
                    KitText(e.name, .small, truncation: .middle)
                    if let tool = e.tool { Tag(tool, mono: true) }
                    Spacer(minLength: Space.md)
                    AgeText(e.since)
                }
                .accessibilityElement(children: .combine)
            }
        }
        .padding(Space.lg)
        .frame(minWidth: Size.detailPanel / 2)
    }
}

struct CardMoreButton: View {
    @State private var open = false
    let entries: [MenuEntry]

    var body: some View {
        IconButton(.more, label: L.s("board.card.more"), size: .sm, id: "board-card-more") { open.toggle() }
            .kitMenuPopover(isPresented: $open, entries: entries)
    }
}

struct BoardDoneView: View {
    let rows: [DoneRow]
    @Bindable var model: OrbitModel
    let actions: OrbitActions

    var body: some View {
        let split = DoneTimeline.split(rows, expanded: model.doneExpanded)
        VStack(alignment: .leading, spacing: Space.xs) {
            ForEach(split.shown) { row in
                Button { actions.open(row.ref) } label: {
                    HStack(alignment: .firstTextBaseline, spacing: Space.sm) {
                        KitText(row.time, .monoSmall, tone: .tertiary).monospacedDigit()
                        VStack(alignment: .leading, spacing: 0) {
                            KitText(row.title, .small, truncation: .middle)
                            KitText(subtitle(row), .caption, tone: .tertiary, truncation: .middle)
                        }
                        Spacer(minLength: 0)
                    }
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .kitFocusable()
                .kitContextMenu(actions.menu(row.ref))
                .accessibilityLabel(L.f("board.done.a11y", row.title, row.time))
            }
            if split.more > 0 || model.doneExpanded && rows.count > DoneTimeline.visible {
                KitButton(split.more > 0 ? L.f("board.done.more", split.more) : L.s("board.done.less"), variant: .ghost, id: "board-done-more") {
                    model.doneExpanded.toggle()
                }
            }
        }
    }

    private func subtitle(_ row: DoneRow) -> String {
        guard let n = row.files else { return row.project }
        return "\(row.project), " + L.n("board.done.files", n)
    }
}
