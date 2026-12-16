import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

struct CanvasDivider: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    @State private var dragging = false
    @State private var live: Double?
    let geom: CanvasDividerGeom
    let onRatio: (Double) -> Void
    let onReset: () -> Void

    private static let step = 0.05

    var body: some View {
        let p = theme.palette
        let line = geom.line
        let hit = Size.seamHit
        let shown = live ?? geom.ratio
        let active = hovering || dragging
        let frame = geom.row ? CGSize(width: hit, height: geom.area.height) : CGSize(width: geom.area.width, height: hit)
        let origin = geom.row ? CGPoint(x: line.minX - hit / 2, y: line.minY) : CGPoint(x: line.minX, y: line.minY - hit / 2)
        Color.clear
            .frame(width: frame.width, height: frame.height)
            .overlay {
                Rectangle()
                    .fill(active ? (WsSnap.isStop(shown) ? p.accent : p.accent.with(alpha: 0.7)).color : Color.clear)
                    .frame(width: geom.row ? 2 : nil, height: geom.row ? nil : 2)
                    .overlay { if active { grip(p) } }
            }
            .overlay {
                if dragging { LabelChip(text: WsSnap.label(shown), error: false).position(x: frame.width / 2, y: frame.height / 2) }
            }
            .contentShape(Rectangle())
            .offset(x: origin.x, y: origin.y)
            .onHover { inside in
                hovering = inside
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

    private func grip(_ p: Palette) -> some View {
        let dots = ForEach(0..<3, id: \.self) { _ in Circle().fill(p.onAccent.color).frame(width: 3, height: 3) }
        return Group {
            if geom.row { VStack(spacing: 3) { dots } } else { HStack(spacing: 3) { dots } }
        }
        .padding(2)
        .background(Capsule().fill(p.accent.color))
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
