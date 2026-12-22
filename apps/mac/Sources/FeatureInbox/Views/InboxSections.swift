import SwiftUI
import OrreryBridge
import OrreryUI

extension InboxSection {
    var status: SessionStatus {
        switch self {
        case .answer, .clash: .waiting
        case .error: .error
        case .note: .idle
        case .done: .done
        }
    }
}

struct InboxSectionView: View {
    let rows: InboxSectionRows
    let model: InboxModel
    let actions: InboxActions

    var body: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            HStack(spacing: Space.sm) {
                KitIcon(Icon.status(rows.section.status), size: .sm, tone: .status(rows.section.status))
                KitText(L.s("inbox.section.\(rows.section.rawValue)"), .smallStrong, tone: .status(rows.section.status))
                KitText("\(rows.count)", .small, tone: .tertiary)
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            .kitID("inbox", "section", part: rows.section.rawValue)
            ForEach(rows.groups) { InboxGroupView(group: $0, model: model, actions: actions) }
        }
    }
}

enum InboxKeyHandling {
    @MainActor
    static func handle(_ press: KeyPress, model: InboxModel, actions: InboxActions) -> KeyPress.Result {
        guard press.modifiers.isDisjoint(with: [.command, .control, .option]) else { return .ignored }
        guard !(NSApp?.keyWindow?.firstResponder is NSTextView) else { return .ignored }
        let key = press.characters.lowercased()
        switch (press.key, key) {
        case (.downArrow, _), (_, "j"): model.move(1)
        case (.upArrow, _), (_, "k"): model.move(-1)
        case (.return, _):
            guard let card = model.selectedCard, card.canOpenPane else { return .ignored }
            actions.openPane(card.session)
        case (_, "e"):
            guard let card = model.selectedCard, InboxKeys.dismissable(card) else { return .ignored }
            model.dismiss(card.id)
            actions.dismissed(card.id)
        case (_, "s"):
            guard let card = model.selectedCard, card.session.isLocal else { return .ignored }
            actions.snooze(card.session)
        case (.escape, _):
            if model.selectedId != nil { model.select(nil) } else { actions.close() }
        default: return .ignored
        }
        return .handled
    }
}

public struct InboxPanel: View {
    @Bindable var model: InboxModel
    let actions: InboxActions
    let openPage: () -> Void
    @FocusState private var focused: Bool

    public init(model: InboxModel, actions: InboxActions, openPage: @escaping () -> Void) {
        self.model = model
        self.actions = actions
        self.openPage = openPage
    }

    public var body: some View {
        PopoverCard(width: Dim.Inbox.panelWidth, id: "inbox") {
            HStack(spacing: Space.md) {
                KitIcon(.inbox, size: .md, tone: .secondary)
                KitText(L.s("inbox.title"), .bodyStrong)
                Spacer(minLength: Space.md)
                KitButton(L.s("inbox.openPage"), icon: .jump, variant: .ghost, id: "inbox-open-page", action: openPage)
            }
            .padding(Space.lg)
            Hairline()
            if model.shown.isEmpty {
                KitText(L.s("inbox.empty.title"), .small, tone: .secondary)
                    .padding(Space.xl)
                    .frame(maxWidth: .infinity)
            } else {
                KitList(model.sections, spacing: Space.xl) { rows in
                    InboxSectionView(rows: rows, model: model, actions: actions)
                        .padding(.horizontal, Space.lg)
                }
                .padding(.vertical, Space.lg)
                .frame(maxHeight: Dim.Inbox.panelMaxHeight)
            }
        }
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .onKeyPress(phases: .down) { press in InboxKeyHandling.handle(press, model: model, actions: actions) }
        .onAppear { Task { @MainActor in focused = true } }
    }
}
