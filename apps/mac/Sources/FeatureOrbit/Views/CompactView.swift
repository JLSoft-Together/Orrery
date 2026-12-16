import SwiftUI
import OrreryBridge
import OrreryUI

public struct CompactView: View {
    let model: OrbitModel
    let actions: OrbitActions
    let exit: () -> Void

    public init(model: OrbitModel, actions: OrbitActions, exit: @escaping () -> Void) {
        self.model = model
        self.actions = actions
        self.exit = exit
    }

    public var body: some View {
        let g = model.compact
        VStack(spacing: 0) {
            PageHeader(.compact, title: L.s("compact.title")) {
                Spacer(minLength: Space.md)
                KitButton(L.s("compact.expand"), icon: .expand, shortcut: CommandId.compact.shortcut, action: exit)
            }
            if g.isEmpty {
                EmptyState(.done, title: L.s("compact.quiet.title"), message: L.s("compact.quiet.message"))
            } else {
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: Space.md) {
                        section("compact.waiting", g.waiting) { CompactWaitingRow(card: $0, actions: actions) }
                        section("compact.running", g.running) { CompactRow(card: $0, actions: actions) }
                        section("compact.other", g.other) { CompactRow(card: $0, actions: actions) }
                    }
                    .frame(maxWidth: Size.compactWidth)
                    .padding(Space.xxl)
                    .frame(maxWidth: .infinity)
                }
            }
        }
        .kitSurface(.surface)
        .onExitCommand(perform: exit)
    }

    @ViewBuilder private func section<Row: View>(_ key: String, _ cards: [OrbitCard], @ViewBuilder row: @escaping (OrbitCard) -> Row) -> some View {
        if !cards.isEmpty {
            SectionLabel(L.f(key, cards.count))
            ForEach(cards) { row($0) }
        }
    }
}

struct CompactWaitingRow: View {
    let card: OrbitCard
    let actions: OrbitActions

    var body: some View {
        ClockReader { now in
            let long = CompactGroups.isLong(card, now: now)
            let snoozed = card.snoozed(at: now)
            Card(tint: snoozed ? nil : .status(.waiting), outline: long && !snoozed ? .status(.error) : nil, spacing: Space.sm) {
                HStack(spacing: Space.md) {
                    KitIcon(Icon.provider(card.provider), size: .md, tone: card.provider.tone)
                    KitText(card.title, .title)
                    Spacer(minLength: Space.md)
                    if long, !snoozed { KitIcon(.alarm, size: .lg, tone: .status(.error)).accessibilityLabel(L.s("compact.longWait")) }
                    AgeText(card.detailSince, style: .title, tone: long && !snoozed ? .status(.error) : .status(.waiting))
                }
                HStack(spacing: Space.sm) {
                    StatusIcon(.waiting, size: .sm)
                    KitText(card.detail ?? L.s(SessionStatus.waiting.labelKey), .body, tone: .secondary)
                    Spacer(minLength: Space.sm)
                    if snoozed, let until = card.snooze?.untilDate {
                        KitIcon(.snooze, size: .sm, tone: .tertiary)
                        KitText(L.f("snooze.until", Format.clock(until)), .small, tone: .tertiary)
                    }
                    if card.isLocal {
                        KitButton(L.s(snoozed ? "snooze.clear" : "snooze.15"), icon: .snooze, variant: .ghost) {
                            actions.snooze(card.ref, snoozed ? nil : 15)
                        }
                        .accessibilityValue(L.s(snoozed ? "snooze.on" : "snooze.off"))
                    }
                }
            }
            .contentShape(KitShape.card)
            .onTapGesture { actions.activate(card) }
            .kitContextMenu(actions.menu(card.ref))
        }
    }
}

extension OrbitActions {
    func activate(_ card: OrbitCard) {
        if card.isLocal, card.processId != nil, jump(card.ref) { return }
        open(card.ref)
    }
}

struct CompactRow: View {
    let card: OrbitCard
    let actions: OrbitActions

    var body: some View {
        ListRow(card.title, strong: true, onTap: { actions.activate(card) }) {
            StatusIcon(card.status)
            KitIcon(Icon.provider(card.provider), size: .sm, tone: card.provider.tone)
        } extra: {
            if let d = card.detail { KitText(String(d.prefix(22)), .small, tone: .tertiary) }
        } trailing: {
            KitText(L.s(card.status.labelKey), .small, tone: .status(card.status))
            AgeText(card.detailSince ?? card.since)
        }
        .kitContextMenu(actions.menu(card.ref))
    }
}
