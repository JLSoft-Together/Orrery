import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

struct CanvasDivider: View {
    @State private var hovering = false
    @State private var dragging = false
    @State private var live: Double?
    let geom: CanvasDividerGeom
    let onRatio: (Double) -> Void
    let onReset: () -> Void

    private static let step = 0.05

    var body: some View {
        let line = geom.line
        let hit = Size.seamHit
        let shown = live ?? geom.ratio
        let frame = geom.row ? CGSize(width: hit, height: geom.area.height) : CGSize(width: geom.area.width, height: hit)
        let origin = geom.row ? CGPoint(x: line.minX - hit / 2, y: line.minY) : CGPoint(x: line.minX, y: line.minY - hit / 2)
        Color.clear
            .frame(width: frame.width, height: frame.height)
            .overlay {
                DividerChrome(vertical: geom.row, hovering: hovering, dragging: dragging, markAlpha: WsSnap.isStop(shown) ? 1 : 0.7)
            }
            .overlay {
                if dragging { LabelChip(text: WsSnap.label(shown), error: false).position(x: frame.width / 2, y: frame.height / 2) }
            }
            .contentShape(Rectangle())
            .offset(x: origin.x, y: origin.y)
            .delayedHover($hovering) { inside in
                if inside { (geom.row ? NSCursor.resizeLeftRight : NSCursor.resizeUpDown).push() } else { NSCursor.pop() }
            }
            .gesture(
                DragGesture(minimumDistance: 1, coordinateSpace: .named(CanvasSpace.name))
                    .onChanged { v in
                        dragging = true
                        let r = WsSnap.snap(WsSnap.clamp(geom.ratio(at: v.location)), span: Double(geom.span))
                        live = r
                        var t = Transaction()
                        t.disablesAnimations = true
                        withTransaction(t) { onRatio(r) }
                    }
                    .onEnded { _ in
                        dragging = false
                        live = nil
                    }
            )
            .onTapGesture(count: 2, perform: onReset)
            .focusable()
            .focusEffectDisabled()
            .onKeyPress(phases: .down) { press in step(press) }
            .accessibilityElement()
            .accessibilityLabel(L.s("ws.resize"))
            .accessibilityValue("\(Int((geom.ratio * 100).rounded()))")
            .accessibilityAdjustableAction { dir in
                onRatio(WsSnap.clamp(geom.ratio + (dir == .increment ? Self.step : -Self.step)))
            }
            .kitID("ws", "divider-\(geom.path.isEmpty ? "root" : geom.path)")
    }

    private func step(_ press: KeyPress) -> KeyPress.Result {
        let delta: Double
        switch (press.key, geom.row) {
        case (.leftArrow, true), (.upArrow, false): delta = -Self.step
        case (.rightArrow, true), (.downArrow, false): delta = Self.step
        default: return .ignored
        }
        onRatio(WsSnap.clamp(geom.ratio + delta))
        return .handled
    }
}
