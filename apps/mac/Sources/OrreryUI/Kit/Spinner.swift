import SwiftUI
import OrreryBridge

public struct Spinner: View {
    @Environment(ThemeStore.self) private var theme
    @State private var started = Date()
    @State private var visible = true
    let name: String
    let size: IconSize
    let tone: Tone
    let label: String?

    public init(_ name: String = "default", size: IconSize = .lg, tone: Tone = .secondary, label: String? = nil) {
        self.name = name
        self.size = size
        self.tone = tone
        self.label = label
    }

    public var body: some View {
        let mode = theme.motion
        Group {
            if mode == .full {
                rotating(mode)
            } else {
                resting
            }
        }
        .trackWindowVisible($visible)
        .kitID("spinner", name)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label ?? L.s("state.loading"))
    }

    private func rotating(_ mode: MotionMode) -> some View {
        HStack(spacing: Space.sm) {
            TimelineView(.animation(paused: !visible)) { ctx in
                let elapsed = UInt64(max(0, ctx.date.timeIntervalSince(started) * 1000))
                let frame = MotionBridge.spinnerFrame(mode, elapsedMs: elapsed)
                Arc(sweepDeg: frame.sweepDeg)
                    .stroke(tone.rgba(theme.palette).color, style: StrokeStyle(lineWidth: stroke, lineCap: .round))
                    .rotationEffect(.degrees(frame.angleDeg))
                    .frame(width: diameter, height: diameter)
            }
            if let label { KitText(label, .small, tone: .secondary) }
        }
    }

    private var resting: some View {
        HStack(spacing: Space.sm) {
            Circle()
                .fill(tone.rgba(theme.palette).color)
                .frame(width: diameter / 3, height: diameter / 3)
                .frame(width: diameter, height: diameter)
            KitText(label ?? L.s("state.loading"), .small, tone: .secondary)
        }
    }

    private var diameter: CGFloat { size.rawValue + 4 }
    private var stroke: CGFloat { max(1.5, size.rawValue / 8) }
}

struct Arc: Shape {
    let sweepDeg: Double

    func path(in rect: CGRect) -> Path {
        var p = Path()
        let r = min(rect.width, rect.height) / 2
        p.addArc(center: CGPoint(x: rect.midX, y: rect.midY), radius: r - 1, startAngle: .degrees(0), endAngle: .degrees(sweepDeg), clockwise: false)
        return p
    }
}
