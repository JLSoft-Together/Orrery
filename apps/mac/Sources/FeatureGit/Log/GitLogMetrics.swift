import SwiftUI
import AppKit
import OrreryUI

public enum GitLogMetrics {
    public static let rowHeight: CGFloat = 24
    public static let loadMoreAhead = 40
    public static let sideMin: CGFloat = 200
    public static let sideMax: CGFloat = 720
    public static let sideDefault: CGFloat = 340
    public static let refsMin: CGFloat = 140
    public static let refsMax: CGFloat = 480
    public static let refsDefault: CGFloat = 200
    public static let toolbarWidth: CGFloat = 32
    public static let splitMin = 0.2
    public static let splitMax = 0.8
    public static let minMiddle: CGFloat = 240
    public static let textMin: CGFloat = 140
    public static let branchMax: CGFloat = 190
    public static let userMax: CGFloat = 160
    public static let dateMax: CGFloat = 160
    public static let dateField: CGFloat = 120

    public static func widthKey() -> String { "ccm.mac.log.v1.side" }
    public static func splitKey() -> String { "ccm.mac.log.v1.split" }
    public static func previewKey() -> String { "ccm.mac.log.v1.previewSplit" }
    public static func refsKey() -> String { "ccm.mac.log.v1.refs" }

    public static func clampSide(_ w: CGFloat, total: CGFloat) -> CGFloat {
        let hi = total > 0 ? min(sideMax, max(120, (total - minMiddle - 8) * 0.55)) : sideMax
        return min(max(w, min(sideMin, hi)), hi)
    }

    public static func clampRefs(_ w: CGFloat, total: CGFloat, side: CGFloat) -> CGFloat {
        let hi = total > 0 ? min(refsMax, max(100, total - minMiddle - 8 - side - toolbarWidth)) : refsMax
        return min(max(w, min(refsMin, hi)), hi)
    }

    public static func clampFraction(_ f: Double) -> Double { min(max(f, splitMin), splitMax) }

    public static func moved(_ fraction: Double, by dy: CGFloat, total: CGFloat) -> Double {
        guard total > 0 else { return fraction }
        return clampFraction(fraction + Double(dy / total))
    }
}

struct LogRowDivider: View {
    @State private var base: CGFloat?
    let onDrag: (CGFloat) -> Void

    var body: some View {
        Hairline()
            .overlay {
                Color.clear
                    .frame(height: Size.seamHit)
                    .contentShape(Rectangle())
                    .onHover { inside in
                        if inside { NSCursor.resizeUpDown.push() } else { NSCursor.pop() }
                    }
                    .gesture(
                        DragGesture(minimumDistance: 1, coordinateSpace: .global)
                            .onChanged { v in
                                let last = base ?? 0
                                base = v.translation.height
                                var t = Transaction()
                                t.disablesAnimations = true
                                withTransaction(t) { onDrag(v.translation.height - last) }
                            }
                            .onEnded { _ in base = nil }
                    )
            }
            .zIndex(1)
            .accessibilityLabel(L.s("ws.resize"))
            .accessibilityAddTraits(.allowsDirectInteraction)
    }
}
