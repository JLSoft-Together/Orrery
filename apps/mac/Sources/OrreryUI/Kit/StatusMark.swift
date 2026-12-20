import SwiftUI
import OrreryBridge

public enum StatusMarkShape: Equatable, Sendable {
    case spinner
    case glyph(Icon)
}

public enum StatusMarkPlan {
    public static func shape(_ status: SessionStatus) -> StatusMarkShape {
        status == .working ? .spinner : .glyph(Icon.status(status))
    }

    public static func turn(at date: Date) -> Int {
        let step = Int(date.timeIntervalSinceReferenceDate * 1000) / Dim.StatusMark.stepMs
        return ((step % Dim.AgentMark.steps) + Dim.AgentMark.steps) % Dim.AgentMark.steps
    }

    public static func stroke(side: CGFloat) -> CGFloat {
        side >= Dim.AgentMark.boxLarge ? Dim.AgentMark.strokeLarge : Dim.AgentMark.stroke
    }

    public static func arcStartDegrees(turn: Int) -> Double {
        let fraction = Double(turn) / Double(Dim.AgentMark.steps)
        return (fraction - Dim.StatusMark.arc / 2) * 360 - 90
    }
}

struct SpinnerMark: View {
    @Environment(ThemeStore.self) private var theme
    @State private var visible = true
    let side: CGFloat
    let ink: RGBA

    var body: some View {
        let width = StatusMarkPlan.stroke(side: side)
        let inset = width / 2
        Group {
            if theme.motion == .full {
                TimelineView(.animation(minimumInterval: Double(Dim.StatusMark.stepMs) / 1000, paused: !visible)) { ctx in
                    ring(width: width, inset: inset, turn: StatusMarkPlan.turn(at: ctx.date))
                }
            } else {
                Circle().inset(by: inset).stroke(ink.color, lineWidth: width)
            }
        }
        .frame(width: side, height: side)
        .trackWindowVisible($visible)
    }

    private func ring(width: CGFloat, inset: CGFloat, turn: Int) -> some View {
        ZStack {
            Circle().inset(by: inset).stroke(ink.with(alpha: Dim.AgentMark.track).color, lineWidth: width)
            Circle().inset(by: inset).trim(from: 0, to: Dim.StatusMark.arc)
                .stroke(ink.color, style: StrokeStyle(lineWidth: width, lineCap: .butt))
                .rotationEffect(.degrees(StatusMarkPlan.arcStartDegrees(turn: turn)))
        }
    }
}
