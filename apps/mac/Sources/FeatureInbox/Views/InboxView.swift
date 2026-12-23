import SwiftUI
import OrreryBridge
import OrreryUI

public struct InboxActions {
    public var answer: (String, AnswerChoice) -> Void
    public var openPane: (SessionRef) -> Void
    public var viewDiff: (SessionRef) -> Void
    public var review: (SessionRef) -> Void
    public var snooze: (SessionRef) -> Void
    public var close: () -> Void
    public var dismissed: (String) -> Void
    public var openPlan: (SessionRef) -> Void
    public var adopt: (SessionRef) -> Void

    public init(
        answer: @escaping (String, AnswerChoice) -> Void, openPane: @escaping (SessionRef) -> Void,
        viewDiff: @escaping (SessionRef) -> Void = { _ in }, review: @escaping (SessionRef) -> Void = { _ in },
        snooze: @escaping (SessionRef) -> Void = { _ in }, close: @escaping () -> Void = {},
        dismissed: @escaping (String) -> Void = { _ in }, openPlan: @escaping (SessionRef) -> Void = { _ in },
        adopt: @escaping (SessionRef) -> Void = { _ in }
    ) {
        self.dismissed = dismissed
        self.openPlan = openPlan
        self.adopt = adopt
        self.snooze = snooze
        self.close = close
        self.answer = answer
        self.openPane = openPane
        self.viewDiff = viewDiff
        self.review = review
    }
}

public struct InboxView: View {
    @Bindable var model: InboxModel
    let actions: InboxActions
    @State private var hinted = false

    public init(model: InboxModel, actions: InboxActions) {
        self.model = model
        self.actions = actions
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.inbox, title: L.s("inbox.title")) {
                if model.waitingCount > 0 {
                    ToneChip(L.f("inbox.waiting", model.waitingCount), icon: .waiting, tone: .status(.waiting))
                }
                Spacer(minLength: Space.md)
                FilterChip(L.s("inbox.filter.all"), count: model.total, selected: model.machineFilter == nil) { model.machineFilter = nil }
                ForEach(model.filters) { f in
                    FilterChip(f.name, count: f.count, icon: .hosts, selected: model.machineFilter == f.id) { model.machineFilter = f.id }
                }
            }
            if model.shown.isEmpty {
                EmptyState(.done, title: L.s("inbox.empty.title"), message: L.s("inbox.empty.message"))
            } else {
                KitList(model.sections, spacing: Space.xxl) { rows in
                    InboxSectionView(rows: rows, model: model, actions: actions)
                        .padding(.horizontal, Space.xxl + Space.xxs)
                }
                .padding(.vertical, Space.xl)
            }
            if hinted && !model.shown.isEmpty {
                KitText(L.s("inbox.hint"), .caption, tone: .tertiary, lines: 2)
                    .padding(.horizontal, Space.xxl)
                    .padding(.vertical, Space.sm)
                    .kitID("inbox", "hint")
            }
        }
        .elevation(.raised, surface: .surface)
        .focusable()
        .focusEffectDisabled()
        .onKeyPress(phases: .down) { press in handle(press) }
        .kitID("inbox", "panel")
    }

    private func handle(_ press: KeyPress) -> KeyPress.Result {
        let result = InboxKeyHandling.handle(press, model: model, actions: actions)
        if result == .handled { hinted = true }
        return result
    }
}

public enum InboxKeys {
    public static func dismissable(_ card: InboxCard) -> Bool {
        card.kind == .error || card.kind == .changes || card.kind == .waiting
    }
}

struct InboxGroupView: View {
    let group: InboxGroup
    let model: InboxModel
    let actions: InboxActions

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                HStack(spacing: Space.md) {
                    KitIcon(.hosts, size: .md, tone: .secondary)
                    KitText(group.machine.name, .smallStrong)
                    if let role = group.machine.role { RoleBadge(role) }
                    KitText([group.project, group.branch].compactMap { $0 }.joined(separator: " / "), .small, tone: .secondary, truncation: .middle)
                    Tag(group.sessionTitle)
                }
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(InboxA11y.groupLabel(group))
                .accessibilityAddTraits(.isHeader)
                if let plan = group.plan, let ref = group.cards.first?.session {
                    PlanChip(plan) { actions.openPlan(ref) }
                }
            }
            .accessibilityElement(children: .contain)
            ForEach(group.cards) { card in
                InboxCardView(card: card, selected: model.selectedId == card.id, answer: card.questionId.flatMap { model.answers[$0] }, canSend: model.canSend(card), actions: actions, model: model) {
                    model.dismiss(card.id)
                    actions.dismissed(card.id)
                } select: {
                    model.select(card.id)
                }
            }
        }
    }
}

struct InboxCardView: View {
    let card: InboxCard
    let selected: Bool
    let answer: AnswerState?
    let canSend: Bool
    let actions: InboxActions
    let model: InboxModel
    let dismiss: () -> Void
    let select: () -> Void

    var body: some View {
        Card(tint: tint, selected: selected) {
            HStack(spacing: Space.md) {
                StatusIcon(card.status)
                KitText(L.s("inbox.kind.\(card.kind.rawValue)"), .bodyStrong, tone: .status(card.status))
                Tag(card.provider.rawValue)
                Spacer(minLength: Space.md)
                if card.since != nil {
                    KitIcon(.waiting, size: .sm, tone: .tertiary)
                    AgeText(card.since)
                }
            }
            if let message = card.message, !message.isEmpty { KitText(message, .body, tone: .secondary, lines: 3) }
            if let detail = card.detail { CodeBlock(detail) }
            if let diff = card.diff { CodeBlock(L.f("inbox.diff", diff.files, diff.insertions, diff.deletions)) }
            if card.takesText { replyRow }
            FlowRow {
                ForEach(Array(card.choices.enumerated()), id: \.element.id) { i, choice in
                    KitButton(choice.label, variant: i == 0 ? .primary : .secondary, disabled: !canSend) {
                        actions.answer(card.id, choice)
                    }
                }
                if card.kind == .changes && card.canInspect {
                    KitButton(L.s("inbox.viewDiff"), icon: .diff, variant: .primary) { actions.viewDiff(card.session) }
                    KitButton(L.s("changes.review"), icon: .codex) { actions.review(card.session) }
                        .help(L.s("changes.review.help"))
                } else {
                    KitButton(L.s("inbox.openPane"), icon: .jump, variant: card.choices.isEmpty ? .primary : .secondary) {
                        actions.openPane(card.session)
                    }
                }
                if card.session.isLocal && model.external.contains(card.session.id) {
                    KitButton(L.s("adopt.open"), icon: .jump) { actions.adopt(card.session) }
                        .help(L.s("adopt.tip"))
                        .kitID("inbox", card.id, part: "adopt")
                }
                if card.session.isLocal {
                    KitButton(L.s("inbox.snooze"), icon: .waiting, variant: .ghost) { actions.snooze(card.session) }
                        .kitID("inbox", card.id, part: "snooze")
                }
                if InboxKeys.dismissable(card) {
                    KitButton(L.s("inbox.dismiss"), variant: .ghost, action: dismiss)
                        .kitID("inbox", card.id, part: "dismiss")
                }
            }
            note
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(InboxA11y.cardLabel(card))
        .accessibilityAddTraits(selected ? .isSelected : [])
        .kitID("inbox", card.id)
        .contentShape(Rectangle())
        .onTapGesture { select() }
    }

    private var replyRow: some View {
        HStack(spacing: Space.md) {
            KitTextField(
                L.s("inbox.reply.placeholder"), text: Binding(get: { model.drafts[card.id] ?? "" }, set: { model.drafts[card.id] = $0 }),
                id: "inbox-reply-\(card.id)", onSubmit: send
            )
            KitButton(L.s("inbox.reply.send"), icon: .send, variant: .primary, disabled: !model.canSendText(card.id), action: send)
                .kitID("inbox", card.id, part: "send")
        }
    }

    private func send() {
        Task { await model.sendDraft(card.id) }
    }

    private var tint: Tone? {
        switch card.kind {
        case .changes: .status(.done)
        case .error: .status(.error)
        default: .status(.waiting)
        }
    }

    @ViewBuilder private var note: some View {
        if !card.choices.isEmpty && !card.canAnswer {
            KitText(L.s("inbox.note.role"), .caption, tone: .tertiary)
        } else if let answer {
            switch answer {
            case .sending(let label): KitText(L.f("inbox.note.sending", label), .caption, tone: .tertiary)
            case .sent(let label): KitText(L.f("inbox.note.sent", label), .caption, tone: .status(.done))
            case .unavailable: KitText(L.s("inbox.note.unavailable"), .caption, tone: .status(.error), lines: 2)
            case .refused: KitText(L.s("inbox.note.refused"), .caption, tone: .status(.error))
            }
        } else if !card.choices.isEmpty {
            KitText(L.s("inbox.note.owner"), .caption, tone: .tertiary)
        } else if card.takesText {
            KitText(L.s("inbox.reply.note"), .caption, tone: .tertiary, lines: 2)
        }
    }
}
