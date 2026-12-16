import SwiftUI

public enum WizardPhase: Sendable, Equatable {
    case done, current, todo

    public static func of(_ index: Int, current: Int) -> WizardPhase {
        index < current ? .done : index == current ? .current : .todo
    }
}

public struct WizardSteps: View {
    @Environment(ThemeStore.self) private var theme
    let steps: [String]
    let current: Int
    let id: String

    public init(_ steps: [String], current: Int, id: String) {
        self.steps = steps
        self.current = min(max(current, 0), max(steps.count - 1, 0))
        self.id = id
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.md) {
            ForEach(Array(steps.enumerated()), id: \.offset) { i, name in
                let phase = WizardPhase.of(i, current: current)
                HStack(spacing: Space.sm) {
                    ZStack {
                        Circle().fill(phase == .todo ? Color.clear : p.accent.color)
                        Circle().strokeBorder((phase == .todo ? p.line2 : p.accent).color, lineWidth: 1.5)
                        if phase == .done { KitIcon(.check, size: .xs, tone: .inverse, weight: .bold) }
                        else { KitText(String(i + 1), .caption, tone: phase == .current ? .inverse : .tertiary) }
                    }
                    .frame(width: Size.avatar, height: Size.avatar)
                    KitText(name, .small, tone: phase == .current ? .primary : .tertiary)
                    if i < steps.count - 1 { Rectangle().fill(p.line2.color).frame(width: Size.avatar, height: Size.seam) }
                }
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(L.f("wizard.step", i + 1, steps.count, name))
                .accessibilityValue(phase == .done ? L.s("wizard.done") : phase == .current ? L.s("wizard.current") : L.s("wizard.todo"))
                .accessibilityAddTraits(phase == .current ? .isSelected : [])
            }
        }
        .accessibilityElement(children: .contain)
        .kitID("stepper", id)
    }
}
