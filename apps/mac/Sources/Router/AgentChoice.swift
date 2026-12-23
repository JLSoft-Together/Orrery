import SwiftUI
import Observation
import OrreryBridge
import OrreryUI

public struct AgentChoice: Sendable, Equatable, Identifiable {
    public let id: String
    public let title: String
    public let project: String
    public let status: SessionStatus?
}

public enum AgentChoiceResolve: Equatable {
    case none
    case one(String)
    case ask

    public static func of(_ list: [AgentChoice], focused: String?) -> AgentChoiceResolve {
        if list.isEmpty { return .none }
        if list.count == 1 { return .one(list[0].id) }
        if let focused, list.contains(where: { $0.id == focused }) { return .one(focused) }
        return .ask
    }
}

@MainActor
@Observable
public final class AgentChoiceModel {
    public let choices: [AgentChoice]
    public private(set) var selected = 0
    @ObservationIgnored let pick: (String) -> Void

    public init(choices: [AgentChoice], pick: @escaping (String) -> Void) {
        self.choices = choices
        self.pick = pick
    }

    public func move(_ step: Int) {
        guard !choices.isEmpty else { return }
        selected = (selected + step + choices.count) % choices.count
    }

    public func choose(_ index: Int) {
        guard choices.indices.contains(index) else { return }
        pick(choices[index].id)
    }

    public func chooseSelected() {
        choose(selected)
    }
}

struct AgentChoiceDialog: View {
    static let size = CGSize(width: 520, height: 420)
    let model: AgentChoiceModel
    let dismiss: () -> Void
    @FocusState private var focused: Bool

    var body: some View {
        SizedDialog(.settings, title: L.s("agentChoice.title"), size: Self.size, dismiss: dismiss) {
            ScrollView {
                VStack(alignment: .leading, spacing: Space.xs) {
                    KitText(L.s("agentChoice.body"), .small, tone: .secondary)
                    ForEach(Array(model.choices.enumerated()), id: \.element.id) { index, choice in
                        row(index, choice)
                    }
                }
                .padding(Space.md)
            }
        } footer: {
            KitButton(L.s("action.close"), key: .cancel) { dismiss() }
            Spacer(minLength: 0)
            KitButton(L.s("agentChoice.fill"), variant: .primary) { model.chooseSelected() }
        }
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onAppear { focused = true }
        .onKeyPress(.upArrow) { model.move(-1); return .handled }
        .onKeyPress(.downArrow) { model.move(1); return .handled }
        .onKeyPress(.return) { model.chooseSelected(); return .handled }
        .onKeyPress(characters: .decimalDigits) { press in
            guard let n = Int(press.characters), n >= 1, n <= model.choices.count else { return .ignored }
            model.choose(n - 1)
            return .handled
        }
    }

    private func row(_ index: Int, _ choice: AgentChoice) -> some View {
        Button { model.choose(index) } label: {
            HStack(spacing: Space.md) {
                KitIcon(model.selected == index ? .chevronRight : .run, size: .sm, tone: .secondary)
                VStack(alignment: .leading, spacing: Space.xxs) {
                    KitText(choice.title, .body, lines: 1)
                    KitText(choice.project, .small, tone: .tertiary, lines: 1)
                }
                Spacer(minLength: 0)
                if let status = choice.status { StatusBadge(status) }
            }
            .padding(Space.sm)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(outline: KitShape.control) { model.choose(index) }
        .accessibilityAddTraits(model.selected == index ? .isSelected : [])
    }
}
