import SwiftUI
import OrreryBridge

public struct PlanChip: View {
    @Environment(ThemeStore.self) private var theme
    let progress: PlanProgress
    let action: () -> Void

    public init(_ progress: PlanProgress, action: @escaping () -> Void = {}) {
        self.progress = progress
        self.action = action
    }

    private var tone: Tone {
        if progress.stale { return .status(.stale) }
        return progress.isComplete ? .status(.done) : .status(.working)
    }

    public var body: some View {
        let ink = tone.rgba(theme.palette).color
        Button(action: action) {
            HStack(spacing: Space.xs) {
                PlanRing(fraction: progress.fraction, ink: ink)
                KitText(L.f("plan.chip", progress.done, progress.total), .captionStrong, tone: tone)
                if progress.stale { KitText(L.s("plan.state.stale"), .caption, tone: tone) }
            }
            .padding(.leading, Space.sm)
            .padding(.trailing, Space.md)
            .padding(.vertical, Space.xxs)
            .background(theme.tokens.fillColor, in: Capsule())
            .fixedSize()
        }
        .buttonStyle(.plain)
        .accessibilityLabel(L.f("plan.a11y", progress.done, progress.total))
        .accessibilityHint(L.s("plan.chip.hint"))
        .help(L.s("plan.chip.hint"))
        .kitID("planchip", progress.label)
    }
}

struct PlanRing: View {
    let fraction: Double
    let ink: Color

    var body: some View {
        ZStack {
            Circle().stroke(ink.opacity(Dim.Plan.trackAlpha), lineWidth: Dim.Plan.ringLine)
            Circle()
                .trim(from: 0, to: fraction)
                .stroke(ink, style: StrokeStyle(lineWidth: Dim.Plan.ringLine, lineCap: .round))
                .rotationEffect(.degrees(-90))
        }
        .padding(Dim.Plan.ringLine / 2)
        .frame(width: Dim.Plan.ring, height: Dim.Plan.ring)
        .accessibilityHidden(true)
    }
}
