import CoreGraphics
import Foundation
import OrreryBridge

public struct CanvasLayout: Equatable {
    public var panes: [String: CGRect] = [:]
    public var frames: [String: CGRect] = [:]
    public var dividers: [CanvasDividerGeom] = []
    public var folded: Set<String> = []
}

public struct CanvasDividerGeom: Equatable, Identifiable {
    public var path: String
    public var row: Bool
    public var ratio: Double
    public var area: CGRect
    public var id: String { path }

    public var line: CGRect {
        let at = row ? area.minX + area.width * ratio : area.minY + area.height * ratio
        return row ? CGRect(x: at, y: area.minY, width: 0, height: area.height) : CGRect(x: area.minX, y: at, width: area.width, height: 0)
    }

    public var span: CGFloat { row ? area.width : area.height }
    public var origin: CGFloat { row ? area.minX : area.minY }

    public func ratio(at point: CGPoint) -> Double {
        guard span > 0 else { return ratio }
        return Double(((row ? point.x : point.y) - origin) / span)
    }
}

public enum CanvasGeometry {
    public static let headHeight: CGFloat = 30
    public static let framePad: CGFloat = 4
    public static let foldStripWidth: CGFloat = 36
    public static var foldStripHeight: CGFloat { headHeight + framePad }
    static let eps = 1e-6

    public static func px(_ b: WsBox, in size: CGSize) -> CGRect {
        CGRect(x: b.x * size.width, y: b.y * size.height, width: b.w * size.width, height: b.h * size.height)
    }

    public static func inset(_ b: WsBox, in size: CGSize, gap: CGFloat) -> CGRect {
        var r = px(b, in: size)
        let h = gap / 2
        if b.x > eps { r.origin.x += h; r.size.width -= h }
        if b.x + b.w < 1 - eps { r.size.width -= h }
        if b.y > eps { r.origin.y += h; r.size.height -= h }
        if b.y + b.h < 1 - eps { r.size.height -= h }
        return r
    }

    public static func chromeInset(_ r: CGRect, in frame: CGRect) -> CGRect {
        var out = r
        if abs(r.minX - frame.minX) < 1.5 { out.origin.x += framePad; out.size.width -= framePad }
        if abs(r.maxX - frame.maxX) < 1.5 { out.size.width -= framePad }
        if abs(r.minY - frame.minY) < 1.5 { out.origin.y += headHeight; out.size.height -= headHeight }
        if abs(r.maxY - frame.maxY) < 1.5 { out.size.height -= framePad }
        return out
    }

    public static func layout(tree: WsTree?, size: CGSize, gap: CGFloat) -> CanvasLayout {
        guard let tree, size.width > 0, size.height > 0 else { return CanvasLayout() }
        var source = tree
        var hidden = Set<String>()
        var locked = Set<String>()
        var shut = Set<String>()
        if tree.hasFolded, let fold = tree.folding(width: size.width, height: size.height, stripWidth: foldStripWidth, stripHeight: foldStripHeight) {
            source = fold.tree
            hidden = fold.foldedKeys
            locked = fold.locked
            shut = fold.shut
        }
        guard let geom = source.geom else { return CanvasLayout() }
        var out = CanvasLayout()
        var frameOf: [String: CGRect] = [:]
        let frames = source.frames
        for fb in geom.frames {
            let r = inset(fb, in: size, gap: gap)
            out.frames[fb.key] = r
            for f in frames where f.project == fb.key { for k in f.keys { frameOf[k] = r } }
        }
        for pb in geom.panes where !hidden.contains(pb.key) {
            let r = inset(pb, in: size, gap: gap)
            out.panes[pb.key] = frameOf[pb.key].map { chromeInset(r, in: $0) } ?? r
        }
        out.dividers = geom.dividers
            .filter { !locked.contains($0.path) && !($0.group.map(shut.contains) ?? false) }
            .map { CanvasDividerGeom(path: $0.path, row: $0.row, ratio: $0.ratio, area: px(WsBox(key: "", x: $0.x, y: $0.y, w: $0.w, h: $0.h), in: size)) }
        out.folded = shut
        return out
    }

    public static func zoomed(key: String, size: CGSize) -> CanvasLayout {
        var out = CanvasLayout()
        out.panes[key] = CGRect(origin: .zero, size: size)
        return out
    }

    public static func isStrip(_ rect: CGRect) -> Bool { rect.width <= foldStripWidth * 2 }

    public static func stage(keys: [String], size: CGSize, gap: CGFloat) -> [String: CGRect] {
        var out: [String: CGRect] = [:]
        for b in WsStage.boxes(keys) { out[b.key] = inset(b, in: size, gap: gap) }
        return out
    }

    public static func dragLabelKey(zone: String?, edge: String?) -> String {
        if zone == "center" || (zone == nil && edge == nil) { return "ws.drag.swap" }
        switch edge ?? zone ?? "" {
        case "left": return "ws.drag.split.left"
        case "right": return "ws.drag.split.right"
        case "top": return "ws.drag.split.top"
        default: return "ws.drag.split.bottom"
        }
    }
}
