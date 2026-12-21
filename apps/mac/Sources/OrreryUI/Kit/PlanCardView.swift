import SwiftUI
import OrreryBridge

public struct PlanCardView: View {
    @Environment(ThemeStore.self) private var theme
    let model: PlanCardModel

    public init(_ model: PlanCardModel) {
        self.model = model
    }

    public var body: some View {
        let p = theme.palette
        Panel(surface: .raised, elevation: .hairline, radius: Radius.card, padding: 0) {
            VStack(alignment: .leading, spacing: 0) {
                header
                PlanBar(progress: model.progress)
                    .padding(.horizontal, Dim.Plan.barInset)
                steps
                if model.stale {
                    KitText(L.s("plan.stale.note"), .caption, tone: .secondary, lines: 2)
                        .padding(.horizontal, Space.xl)
                        .padding(.bottom, Space.md)
                        .kitID("plan", "stale")
                }
                if let recap = model.recap {
                    Rectangle().fill(p.line.color).frame(height: Size.seam)
                    KitText(recap, .small, tone: .secondary, lines: 6)
                        .textSelection(.enabled)
                        .padding(.horizontal, Space.xl)
                        .padding(.vertical, Space.md)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .kitID("plan", "recap")
                }
                Rectangle().fill(p.line.color).frame(height: Size.seam)
                footer
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("plan.title"))
        .accessibilityValue(L.f("plan.a11y", model.progress.done, model.progress.total))
        .kitID("plan", model.id)
    }

    private var header: some View {
        HStack(spacing: Space.md) {
            KitIcon(.plan, size: .sm, tone: .secondary)
            KitText(L.s("plan.title"), .smallStrong)
            Spacer(minLength: Space.md)
            Text(model.progress.label)
                .font(TypeStyle.captionStrong.font)
                .monospacedDigit()
                .foregroundStyle(Tone.secondary.rgba(theme.palette).color)
                .padding(.horizontal, Space.md)
                .padding(.vertical, Space.xxs)
                .background(theme.tokens.fillColor, in: Capsule())
                .accessibilityHidden(true)
                .kitID("plan", "progress")
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.lg)
    }

    private var animated: Bool { theme.motion == .full && !model.stale }

    private var steps: some View {
        VStack(alignment: .leading, spacing: Dim.Plan.stepGap) {
            ForEach(model.steps) { step in
                HStack(alignment: .top, spacing: Space.lg) {
                    stepIcon(step.status)
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        KitText(step.text, step.status == .active ? .smallStrong : .small, tone: textTone(step.status), lines: nil)
                        if let n = model.subagentsLine(at: step.index) {
                            HStack(spacing: Space.xs) {
                                KitIcon(.working, size: .xs, tone: .status(.working))
                                KitText(L.f(n == 1 ? "plan.subagents.one" : "plan.subagents.other", n), .caption, tone: .status(.working))
                            }
                            .kitID("plan", "subagents")
                        }
                    }
                    Spacer(minLength: 0)
                    if step.status == .active, !model.stale {
                        KitText(L.s("plan.step.active"), .captionStrong, tone: .status(.working))
                            .fixedSize()
                            .kitID("plan", "active")
                    }
                }
                .padding(.vertical, Dim.Plan.stepPadY)
                .opacity(model.stale ? Dim.Plan.staleAlpha : 1)
                .accessibilityElement(children: .combine)
                .accessibilityLabel(step.text)
                .accessibilityValue(L.s("plan.step.\(step.status.rawValue)"))
                .kitID("plan", "step\(step.index)")
            }
        }
        .padding(.horizontal, Space.xl)
        .padding(.top, Space.sm)
        .padding(.bottom, Space.md)
    }

    @ViewBuilder
    private func stepIcon(_ status: PlanStepStatus) -> some View {
        switch status {
        case .done:
            KitIcon(.stepDone, size: .md, tone: model.stale ? .status(.stale) : .status(.done))
        case .active:
            KitIcon(.stepActive, size: .md, tone: model.stale ? .status(.stale) : .status(.working))
                .symbolEffect(.pulse, options: .repeating, isActive: animated)
        case .pending:
            KitIcon(.stepPending, size: .md, tone: .status(.idle))
        }
    }

    private func textTone(_ status: PlanStepStatus) -> Tone {
        switch status {
        case .done: .tertiary
        case .active: .primary
        case .pending: .secondary
        }
    }

    private var footer: some View {
        HStack(spacing: Space.md) {
            Circle().fill(sourceTone.rgba(theme.palette).color).frame(width: Dim.Plan.dot, height: Dim.Plan.dot)
            KitText(L.s("plan.source.\(model.source.rawValue)"), .caption, tone: sourceTone)
            Spacer(minLength: Space.md)
            if model.stale {
                KitIcon(.waiting, size: .xs, tone: .status(.stale))
                KitText(L.s("plan.state.stale"), .captionStrong, tone: .status(.stale))
            } else if model.isComplete {
                KitIcon(.check, size: .xs, tone: .status(.done))
                KitText(L.s("plan.state.done"), .captionStrong, tone: .status(.done))
            } else {
                KitIcon(.working, size: .xs, tone: .status(.working))
                KitText(L.s("plan.state.running"), .captionStrong, tone: .status(.working))
            }
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.md)
        .kitID("plan", "footer")
    }

    private var sourceTone: Tone { .agentClaude }
}

struct PlanBar: View {
    @Environment(ThemeStore.self) private var theme
    let progress: PlanProgress

    var body: some View {
        GeometryReader { geo in
            ZStack(alignment: .leading) {
                Capsule().fill(theme.tokens.fillColor)
                Capsule()
                    .fill(progress.stale ? theme.tokens.staleColor : theme.tokens.doneColor)
                    .frame(width: geo.size.width * progress.fraction)
            }
        }
        .frame(height: Dim.Plan.barHeight)
        .accessibilityHidden(true)
    }
}
