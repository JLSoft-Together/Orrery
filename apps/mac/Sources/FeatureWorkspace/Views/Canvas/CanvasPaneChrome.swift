import SwiftUI
import OrreryBridge
import OrreryUI

struct DimVeil: View {
    @Environment(ThemeStore.self) private var theme
    let on: Bool

    var body: some View {
        if on {
            Rectangle()
                .fill(theme.palette.surface.with(alpha: 0.38).color)
                .allowsHitTesting(false)
                .transition(.opacity)
                .kitID("ws", "dim-veil")
        }
    }
}

struct SplitHintBanner: View {
    @Environment(ThemeStore.self) private var theme
    let count: Int
    let accept: () -> Void
    let skip: () -> Void

    var body: some View {
        let p = theme.palette
        HStack(spacing: Space.lg) {
            KitIcon(.split, size: .sm, tone: .secondary)
            KitText(L.f("ws.hint.text", count), .small)
            KitButton(L.s("ws.hint.accept"), variant: .primary, id: "ws-hint-accept", action: accept)
            KitButton(L.s("ws.hint.skip"), variant: .secondary, id: "ws-hint-skip", action: skip)
        }
        .padding(.horizontal, Space.xl)
        .frame(height: Size.button + 8)
        .shapeChrome(RoundedRectangle(cornerRadius: Radius.card), fill: p.raised, stroke: p.line2)
        .fixedSize()
        .padding(.top, Space.xl)
        .kitID("ws", "split-hint")
    }
}
