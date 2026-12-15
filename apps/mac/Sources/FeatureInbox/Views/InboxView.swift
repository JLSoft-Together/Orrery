import SwiftUI
import OrreryBridge
import OrreryUI

public struct InboxActions {
    public var answer: (String, AnswerChoice) -> Void
    public var openPane: (SessionRef) -> Void
    public var viewDiff: (SessionRef) -> Void
    public var review: (SessionRef) -> Void

    public init(
        answer: @escaping (String, AnswerChoice) -> Void, openPane: @escaping (SessionRef) -> Void,
        viewDiff: @escaping (SessionRef) -> Void = { _ in }, review: @escaping (SessionRef) -> Void = { _ in }
    ) {
        self.answer = answer
        self.openPane = openPane
        self.viewDiff = viewDiff
        self.review = review
    }
}

public struct InboxView: View {
    @Bindable var model: InboxModel
    let actions: InboxActions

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
                KitList(model.shown, spacing: Space.xxl) { group in
                    InboxGroupView(group: group, model: model, actions: actions)
                        .padding(.horizontal, Space.xxl + Space.xxs)
                }
                .padding(.vertical, Space.xl)
            }
        }
        .elevation(.raised, surface: .surface)
    }
}

struct InboxGroupView: View {
    let group: InboxGroup
    let model: InboxModel
    let actions: InboxActions

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                KitIcon(.hosts, size: .md, tone: .secondary)
                KitText(group.machine.name, .smallStrong)
                if let role = group.machine.role { RoleBadge(role) }
                KitText([group.project, group.branch].compactMap { $0 }.joined(separator: " / "), .small, tone: .secondary, truncation: .middle)
                Tag(group.sessionTitle)
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            ForEach(group.cards) { card in
                InboxCardView(card: card, answer: card.questionId.flatMap { model.answers[$0] }, canSend: model.canSend(card), actions: actions) {
                    model.dismiss(card.id)
                }
            }
        }
    }
}

struct InboxCardView: View {
    let card: InboxCard
    let answer: AnswerState?
    let canSend: Bool
    let actions: InboxActions
    let dismiss: () -> Void

    var body: some View {
        Card(tint: tint) {
            HStack(spacing: Space.md) {
                StatusIcon(card.status)
                KitText(L.s("inbox.kind.\(card.kind.rawValue)"), .bodyStrong, tone: .status(card.status))
                Tag(card.provider.rawValue)
                Spacer(minLength: Space.md)
                if !card.age.isEmpty {
                    KitIcon(.waiting, size: .sm, tone: .tertiary)
                    KitText(card.age, .small, tone: .tertiary)
                }
            }
            if let message = card.message, !message.isEmpty { KitText(message, .body, tone: .secondary, lines: 3) }
            if let detail = card.detail { CodeBlock(detail) }
            if let diff = card.diff { CodeBlock(L.f("inbox.diff", diff.files, diff.insertions, diff.deletions)) }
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
                if card.kind == .error || card.kind == .changes || card.kind == .waiting {
                    KitButton(L.s("inbox.dismiss"), variant: .ghost, action: dismiss)
                }
            }
            note
        }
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
        }
    }
}
