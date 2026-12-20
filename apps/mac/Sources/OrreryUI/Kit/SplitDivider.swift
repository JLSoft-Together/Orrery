import SwiftUI
import AppKit

public struct SplitDivider: View {
    @State private var base: CGFloat?
    @State private var hovering = false
    @State private var dragging = false
    let onDrag: (CGFloat) -> Void
    let onReset: () -> Void

    public init(onDrag: @escaping (CGFloat) -> Void, onReset: @escaping () -> Void = {}) {
        self.onDrag = onDrag
        self.onReset = onReset
    }

    public var body: some View {
        Color.clear
            .frame(width: DividerLook.hit)
            .overlay { DividerChrome(vertical: true, hovering: hovering, dragging: dragging) }
            .contentShape(Rectangle())
            .delayedHover($hovering) { inside in
                if inside { NSCursor.resizeLeftRight.push() } else { NSCursor.pop() }
            }
            .gesture(
                DragGesture(minimumDistance: 1, coordinateSpace: .global)
                    .onChanged { v in
                        dragging = true
                        let last = base ?? 0
                        base = v.translation.width
                        var t = Transaction()
                        t.disablesAnimations = true
                        withTransaction(t) { onDrag(v.translation.width - last) }
                    }
                    .onEnded { _ in
                        base = nil
                        dragging = false
                    }
            )
            .onTapGesture(count: 2, perform: onReset)
            .accessibilityLabel(L.s("ws.resize"))
            .accessibilityAddTraits(.allowsDirectInteraction)
    }
}
