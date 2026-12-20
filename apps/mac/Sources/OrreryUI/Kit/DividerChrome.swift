import SwiftUI

public enum DividerLook {
    public static let line = Dim.Panes.splitLine
    public static let hit = Dim.Panes.splitHit
    public static let hoverWidth = Dim.Panes.splitHoverWidth
    public static let mark = Dim.Panes.splitMark
    public static let delayMs = Dim.Timing.splitDelayMs

    public static func fill(dragging: Bool) -> Double {
        dragging ? Dim.Panes.splitDragFill : Dim.Panes.splitHoverFill
    }

    public static func shows(hoverElapsedMs: Int) -> Bool { hoverElapsedMs >= delayMs }
}

public struct DividerChrome: View {
    @Environment(ThemeStore.self) private var theme
    let vertical: Bool
    let hovering: Bool
    let dragging: Bool
    let markAlpha: Double

    public init(vertical: Bool, hovering: Bool, dragging: Bool, markAlpha: Double = 1) {
        self.vertical = vertical
        self.hovering = hovering
        self.dragging = dragging
        self.markAlpha = markAlpha
    }

    public var body: some View {
        let p = theme.palette
        let on = hovering || dragging
        ZStack {
            if on {
                RoundedRectangle(cornerRadius: Dim.Panes.splitHoverRadius, style: .continuous)
                    .fill(p.ink.with(alpha: DividerLook.fill(dragging: dragging)).color)
                    .frame(width: vertical ? DividerLook.hoverWidth : nil, height: vertical ? nil : DividerLook.hoverWidth)
            }
            Rectangle()
                .fill(p.line.color)
                .frame(width: vertical ? DividerLook.line : nil, height: vertical ? nil : DividerLook.line)
            if on {
                Rectangle()
                    .fill(p.accent.with(alpha: markAlpha).color)
                    .frame(width: vertical ? DividerLook.mark : nil, height: vertical ? nil : DividerLook.mark)
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

private struct DelayedHover: ViewModifier {
    @Binding var shown: Bool
    let delayMs: Int
    let raw: (Bool) -> Void
    @State private var pending: Task<Void, Never>?
    @State private var inside = false

    func body(content: Content) -> some View {
        content
            .onHover { now in
                pending?.cancel()
                inside = now
                raw(now)
                if now {
                    pending = Task { @MainActor in
                        try? await Task.sleep(for: .milliseconds(delayMs))
                        if !Task.isCancelled { shown = true }
                    }
                } else {
                    shown = false
                }
            }
            .onDisappear {
                pending?.cancel()
                if shown { shown = false }
                if inside {
                    inside = false
                    raw(false)
                }
            }
    }
}

extension View {
    public func delayedHover(_ shown: Binding<Bool>, delayMs: Int = DividerLook.delayMs, raw: @escaping (Bool) -> Void = { _ in }) -> some View {
        modifier(DelayedHover(shown: shown, delayMs: delayMs, raw: raw))
    }
}
