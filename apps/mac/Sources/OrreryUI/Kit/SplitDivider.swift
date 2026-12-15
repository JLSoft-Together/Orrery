import SwiftUI
import AppKit

public struct SplitDivider: View {
    @State private var base: CGFloat?
    let onDrag: (CGFloat) -> Void
    let onReset: () -> Void

    public init(onDrag: @escaping (CGFloat) -> Void, onReset: @escaping () -> Void = {}) {
        self.onDrag = onDrag
        self.onReset = onReset
    }

    public var body: some View {
        Color.clear
            .frame(width: Size.seamHit)
            .contentShape(Rectangle())
            .onHover { inside in
                if inside { NSCursor.resizeLeftRight.push() } else { NSCursor.pop() }
            }
            .gesture(
                DragGesture(minimumDistance: 1, coordinateSpace: .global)
                    .onChanged { v in
                        let last = base ?? 0
                        base = v.translation.width
                        var t = Transaction()
                        t.disablesAnimations = true
                        withTransaction(t) { onDrag(v.translation.width - last) }
                    }
                    .onEnded { _ in base = nil }
            )
            .onTapGesture(count: 2, perform: onReset)
            .accessibilityLabel(L.s("ws.resize"))
            .accessibilityAddTraits(.allowsDirectInteraction)
    }
}
