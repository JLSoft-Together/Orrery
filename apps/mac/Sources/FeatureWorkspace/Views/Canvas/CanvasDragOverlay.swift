import SwiftUI
import OrreryBridge
import OrreryUI

struct CanvasDragOverlay: View {
    @Environment(ThemeStore.self) private var theme
    let drag: CanvasDragModel
    let rects: [String: CGRect]

    var body: some View {
        let p = theme.palette
        ZStack(alignment: .topLeading) {
            if let id = drag.sourceId, drag.dragging, let r = rects[id] {
                Rectangle()
                    .fill(p.scrim)
                    .frame(width: r.width, height: r.height)
                    .overlay { KitText(L.s("ws.drag.dragging"), .smallStrong, tone: .inverse) }
                    .offset(x: r.minX, y: r.minY)
            }
            if let pv = drag.state?.preview {
                preview(pv, p)
                if let t = pv.target { compass(t, zone: pv.zone, p) }
                label(pv)
            }
            if drag.dragging { ghost(p) }
        }
        .allowsHitTesting(false)
        .kitID("ws", "drag-overlay")
    }

    private func preview(_ pv: WsPreview, _ p: Palette) -> some View {
        let tint = pv.bad ? p.error : p.accent
        let r = pv.rect
        return RoundedRectangle(cornerRadius: Radius.control)
            .fill(tint.with(alpha: 0.14).color)
            .overlay(RoundedRectangle(cornerRadius: Radius.control).strokeBorder(tint.color, style: StrokeStyle(lineWidth: 2, dash: pv.zone == "center" ? [] : [6, 4])))
            .frame(width: r.width, height: r.height)
            .offset(x: r.left, y: r.top)
    }

    private func compass(_ t: WsRect, zone: String?, _ p: Palette) -> some View {
        CompassTilesView(rect: CGRect(x: t.left, y: t.top, width: t.width, height: t.height), zone: zone, palette: p)
    }

    private func label(_ pv: WsPreview) -> some View {
        let text = pv.bad ? L.f("ws.drag.tooSmall", Int(pv.badLeft), Int(pv.badMin)) : L.s(CanvasGeometry.dragLabelKey(zone: pv.zone, edge: pv.edge))
        let at = CGPoint(x: pv.rect.left + pv.rect.width / 2, y: pv.rect.top + pv.rect.height / 2)
        return LabelChip(text: text, error: pv.bad)
            .position(x: at.x, y: min(max(at.y + 58, 16), drag.size.height - 16))
            .kitID("ws", "drag-label")
    }

    private func ghost(_ p: Palette) -> some View {
        let flip = drag.pointer.x > drag.size.width / 2
        return HStack(spacing: Space.sm) {
            KitIcon(.terminal, size: .sm, tone: .secondary)
            KitText(drag.title, .smallStrong, truncation: .middle)
            if drag.state?.preview == nil { KitText(L.s("ws.drag.hint"), .small, tone: .tertiary) }
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.chip + 4)
        .frame(maxWidth: Size.dragChip)
        .shapeChrome(RoundedRectangle(cornerRadius: Radius.control), fill: p.raised, stroke: p.line2)
        .fixedSize()
        .position(x: drag.pointer.x + (flip ? -130 : 130), y: drag.pointer.y + 18)
        .kitID("ws", "ghost")
    }
}

struct CompassTilesView: View {
    let rect: CGRect
    let zone: String?
    let palette: Palette
    var center: String = "arrow.left.arrow.right"

    var body: some View {
        let p = palette
        ZStack(alignment: .topLeading) {
            ForEach(WsCompass.tiles(rect), id: \.zone) { tile in
                let on = tile.zone == zone
                RoundedRectangle(cornerRadius: Radius.control)
                    .fill(on ? p.accent.color : p.raised.color)
                    .overlay(RoundedRectangle(cornerRadius: Radius.control).strokeBorder(on ? p.accent.color : p.line2.color, lineWidth: 1))
                    .overlay {
                        Image(systemName: symbol(tile.zone))
                            .kitFont(size: Size.dragIcon, weight: .semibold)
                            .foregroundStyle(on ? p.onAccent.color : p.ink2.color)
                    }
                    .frame(width: tile.size, height: tile.size)
                    .offset(x: tile.left, y: tile.top)
                    .kitID("ws", "compass-\(tile.zone)")
            }
        }
    }

    private func symbol(_ zone: String) -> String {
        switch zone {
        case "top": "arrow.up.to.line"
        case "bottom": "arrow.down.to.line"
        case "left": "arrow.left.to.line"
        case "right": "arrow.right.to.line"
        default: center
        }
    }
}

struct LabelChip: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let error: Bool

    var body: some View {
        let p = theme.palette
        KitText(text, .smallStrong, tone: error ? .status(.error) : .primary)
            .padding(.horizontal, Space.lg)
            .frame(height: Size.chip)
            .shapeChrome(Capsule(), fill: p.raised, stroke: error ? p.error : p.line2)
            .fixedSize()
    }
}
