import SwiftUI
import AppKit
import OrreryBridge

public enum Motion {
    public static func seconds(_ mode: MotionMode, _ token: MotionToken) -> Double {
        Double(MotionBridge.tokenMs(mode, token)) / 1000
    }

    public static func animation(_ mode: MotionMode, _ token: MotionToken, ease: MotionEase = .standard) -> Animation? {
        let ms = MotionBridge.tokenMs(mode, token)
        guard ms > 0 else { return nil }
        let p = MotionBridge.easePoints(ease)
        guard p.count == 4 else { return .linear(duration: Double(ms) / 1000) }
        return .timingCurve(p[0], p[1], p[2], p[3], duration: Double(ms) / 1000)
    }

    public static func shift(_ mode: MotionMode) -> CGFloat {
        MotionBridge.moves(mode) ? 8 : 0
    }
}

private struct MotionAnimation<V: Equatable>: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let token: MotionToken
    let ease: MotionEase
    let value: V

    func body(content: Content) -> some View {
        content.animation(Motion.animation(theme.motion, token, ease: ease), value: value)
    }
}

extension View {
    public func motionAnimation<V: Equatable>(_ token: MotionToken = .base, ease: MotionEase = .standard, value: V) -> some View {
        modifier(MotionAnimation(token: token, ease: ease, value: value))
    }

    public func trackWindowVisible(_ visible: Binding<Bool>) -> some View {
        background(WindowVisibilityProbe(visible: visible).frame(width: 0, height: 0))
    }
}

struct WindowVisibilityProbe: NSViewRepresentable {
    @Binding var visible: Bool

    func makeNSView(context: Context) -> ProbeView {
        let view = ProbeView()
        view.onChange = { v in
            if visible != v { visible = v }
        }
        return view
    }

    func updateNSView(_ view: ProbeView, context: Context) {
        view.onChange = { v in
            if visible != v { visible = v }
        }
    }

    final class ProbeView: NSView {
        var onChange: (Bool) -> Void = { _ in }
        private var token: (any NSObjectProtocol)?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let token { NotificationCenter.default.removeObserver(token) }
            token = nil
            guard let window else {
                onChange(false)
                return
            }
            onChange(window.occlusionState.contains(.visible))
            token = NotificationCenter.default.addObserver(forName: NSWindow.didChangeOcclusionStateNotification, object: window, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, let w = self.window else { return }
                    self.onChange(w.occlusionState.contains(.visible))
                }
            }
        }
    }
}

public struct BellShake: View {
    @Environment(ThemeStore.self) private var theme
    @State private var started: Date?
    @State private var visible = true
    let trigger: Int
    let size: IconSize
    let tone: Tone

    public init(trigger: Int, size: IconSize = .md, tone: Tone = .secondary) {
        self.trigger = trigger
        self.size = size
        self.tone = tone
    }

    private static let totalMs: Double = 450

    public var body: some View {
        let mode = theme.motion
        TimelineView(.animation(paused: started == nil || !visible || mode != .full)) { ctx in
            let elapsed = started.map { max(0, ctx.date.timeIntervalSince($0) * 1000) } ?? 0
            let angle = mode == .full && elapsed < Self.totalMs ? MotionBridge.bellAngleDeg(mode, elapsedMs: UInt32(elapsed)) : 0
            KitIcon(.bell, size: size, tone: tone)
                .rotationEffect(.degrees(angle), anchor: .top)
        }
        .trackWindowVisible($visible)
        .kitID("motion", "bell")
        .onChange(of: trigger) { started = theme.motion == .full ? Date() : nil }
        .task(id: started) {
            guard started != nil else { return }
            try? await Task.sleep(for: .milliseconds(Int(Self.totalMs) + 40))
            if !Task.isCancelled { started = nil }
        }
    }
}

public struct CheckPopMark: View {
    @Environment(ThemeStore.self) private var theme
    @State private var started = Date()
    @State private var visible = true
    @State private var finished = false
    let size: IconSize
    let tone: Tone

    public init(size: IconSize = .lg, tone: Tone = .status(.done)) {
        self.size = size
        self.tone = tone
    }

    public var body: some View {
        let mode = theme.motion
        let total = Double(MotionBridge.tokenMs(mode, .base))
        TimelineView(.animation(paused: mode != .full || !visible || finished)) { ctx in
            let elapsed = max(0, ctx.date.timeIntervalSince(started) * 1000)
            let pop = MotionBridge.checkPop(mode, elapsedMs: UInt32(min(elapsed, total)))
            KitIcon(.check, size: size, tone: tone, weight: .semibold)
                .scaleEffect(pop.scale)
                .opacity(mode == .full ? pop.eased : 1)
        }
        .trackWindowVisible($visible)
        .kitID("motion", "check-pop")
        .onAppear { started = Date() }
        .task {
            try? await Task.sleep(for: .milliseconds(Int(total) + 40))
            if !Task.isCancelled { finished = true }
        }
    }
}
