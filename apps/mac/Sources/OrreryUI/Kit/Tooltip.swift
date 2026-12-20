import SwiftUI

public enum TooltipTrigger: Sendable, Equatable {
    case hover, focus
}

public struct TooltipGate: Sendable, Equatable {
    public static let delayMs: UInt64 = UInt64(Dim.Timing.tooltipDelayMs)
    private var since: UInt64?
    private var keyboardFocus = false

    public init() {}

    public mutating func enter(_ nowMs: UInt64) { since = nowMs }
    public mutating func leave() { since = nil }
    public mutating func focus(keyboard: Bool) { keyboardFocus = keyboard }
    public mutating func blur() { keyboardFocus = false }

    public func visible(_ nowMs: UInt64) -> TooltipTrigger? {
        if keyboardFocus { return .focus }
        guard let since, nowMs &- since >= Self.delayMs else { return nil }
        return .hover
    }
}

public enum TooltipText {
    public static func description(_ text: String, keys: String?) -> String {
        guard let keys, !keys.isEmpty else { return text }
        return "\(text), \(keys)"
    }
}

struct TooltipArrow: Shape {
    func path(in rect: CGRect) -> Path {
        var p = Path()
        p.move(to: CGPoint(x: rect.minX, y: rect.maxY))
        p.addLine(to: CGPoint(x: rect.midX, y: rect.minY))
        p.addLine(to: CGPoint(x: rect.maxX, y: rect.maxY))
        p.closeSubpath()
        return p
    }
}

struct TooltipBubble: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let keys: String?

    var body: some View {
        let p = theme.palette
        VStack(spacing: 0) {
            TooltipArrow()
                .fill(p.ink.color)
                .frame(width: Dim.Tip.arrow, height: Dim.Tip.arrow / 2)
            HStack(spacing: Space.md) {
                Text(text).font(TypeStyle.small.font).lineLimit(2)
                if let keys { Text(keys).font(TypeStyle.monoSmall.font).opacity(0.7) }
            }
            .foregroundStyle(p.canvas.color)
            .padding(.horizontal, Dim.Tip.padX)
            .padding(.vertical, Dim.Tip.padY)
            .background(RoundedRectangle(cornerRadius: Dim.Tip.radius, style: .continuous).fill(p.ink.color))
        }
        .fixedSize()
        .allowsHitTesting(false)
        .accessibilityHidden(true)
        .kitID("tooltip", text)
    }
}

struct TooltipModifier: ViewModifier {
    @State private var shown = false
    @State private var pending: Task<Void, Never>?
    let text: String
    let keys: String?

    func body(content: Content) -> some View {
        content
            .onHover { inside in
                pending?.cancel()
                if inside {
                    pending = Task {
                        try? await Task.sleep(nanoseconds: TooltipGate.delayMs * 1_000_000)
                        if !Task.isCancelled { shown = true }
                    }
                } else {
                    shown = false
                }
            }
            .onDisappear { pending?.cancel() }
            .overlay(alignment: .bottom) {
                if shown {
                    TooltipBubble(text: text, keys: keys)
                        .offset(y: Size.button + Space.xs - Dim.Tip.arrow / 2)
                        .transition(.opacity)
                        .zIndex(1)
                }
            }
            .accessibilityHint(TooltipText.description(text, keys: keys))
    }
}

extension View {
    public func kitTooltip(_ text: String, keys: String? = nil) -> some View {
        modifier(TooltipModifier(text: text, keys: keys))
    }

    public func kitTooltip(_ text: String, shortcut: Shortcut) -> some View {
        modifier(TooltipModifier(text: text, keys: shortcut.display))
    }
}
