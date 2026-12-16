import SwiftUI
import OrreryBridge
import OrreryUI

struct RailPeekCard: View {
    let peek: RailPeek
    var mask: (String) -> String = { $0 }
    let open: () -> Void
    let hover: (Bool) -> Void

    var body: some View {
        PopoverCard(width: Size.peek) {
            VStack(alignment: .leading, spacing: Space.md) {
                header
                detail
                tags
                if let note = peek.note { InlineNote(mask(note), icon: .comment) }
                if let until = peek.snoozedUntil {
                    InlineNote(L.f("rail.peek.snoozedUntil", Format.clock(until)), tone: .tertiary, icon: .snooze)
                }
                if !peek.lines.isEmpty { activity }
                footer
            }
            .padding(Space.lg)
        }
        .onHover(perform: hover)
    }

    private var header: some View {
        HStack(spacing: Space.sm) {
            KitIcon(Icon.provider(peek.provider), size: .md, tone: peek.provider.tone)
            KitText(peek.title, .bodyStrong)
            Spacer(minLength: Space.sm)
            StatusBadge(peek.status)
        }
    }

    @ViewBuilder private var detail: some View {
        if peek.detail != nil || peek.question != nil {
            VStack(alignment: .leading, spacing: Space.xs) {
                if let d = peek.detail {
                    HStack(spacing: Space.sm) {
                        KitText(mask(d), .small, tone: .secondary)
                        Spacer(minLength: Space.sm)
                        AgeText(peek.detailSince)
                    }
                }
                if let q = peek.question { KitText(mask(q), .small, tone: .primary, lines: 4) }
            }
        }
    }

    private var tags: some View {
        HStack(spacing: Space.xs) {
            Tag(mask(peek.project))
            if let b = peek.branch { Tag(mask(b), mono: true) }
            if let m = peek.model { Tag(m) }
            if peek.subagents > 0 { Tag(L.f("rail.peek.subagents", peek.subagents)) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .clipped()
    }

    private var activity: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            ForEach(Array(peek.lines.enumerated()), id: \.offset) { _, line in
                KitText(mask(line), .monoSmall, tone: .tertiary)
            }
        }
    }

    private var footer: some View {
        HStack {
            Spacer()
            KitButton(L.s("orbit.action.open"), icon: .expand, action: open)
        }
    }
}
