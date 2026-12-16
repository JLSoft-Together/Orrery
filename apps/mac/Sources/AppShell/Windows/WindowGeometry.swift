import CoreGraphics
import Foundation

struct PixelBounds: Codable, Equatable, Sendable {
    var x: Int
    var y: Int
    var width: Int
    var height: Int
    var maximized: Bool
}

struct ScreenSpec: Equatable, Sendable {
    var frame: CGRect
    var visible: CGRect
    var scale: CGFloat
}

enum WindowGeometry {
    static let topTolerance: CGFloat = 8

    static func primaryHeight(_ screens: [ScreenSpec]) -> CGFloat {
        screens.first?.frame.height ?? 0
    }

    static func topLeft(_ rect: CGRect, primaryHeight: CGFloat) -> CGRect {
        CGRect(x: rect.minX, y: primaryHeight - rect.maxY, width: rect.width, height: rect.height)
    }

    static func hostScreen(_ bounds: PixelBounds, screens: [ScreenSpec]) -> ScreenSpec? {
        let ph = primaryHeight(screens)
        for s in screens where s.scale > 0 {
            let area = topLeft(s.frame, primaryHeight: ph)
            let lx = CGFloat(bounds.x) / s.scale
            let ly = CGFloat(bounds.y) / s.scale
            let lw = CGFloat(bounds.width) / s.scale
            if lx < area.maxX, lx + lw > area.minX, ly >= area.minY - topTolerance, ly < area.maxY { return s }
        }
        return nil
    }

    static func toFrame(_ bounds: PixelBounds, decoration: CGFloat, screens: [ScreenSpec]) -> CGRect? {
        guard let s = hostScreen(bounds, screens: screens) else { return nil }
        let ph = primaryHeight(screens)
        let w = min(CGFloat(bounds.width) / s.scale, s.visible.width)
        let h = min(CGFloat(bounds.height) / s.scale + decoration, s.visible.height)
        let x = CGFloat(bounds.x) / s.scale
        let topY = CGFloat(bounds.y) / s.scale
        var rect = CGRect(x: x, y: ph - (topY + h), width: w, height: h)
        if rect.maxY > s.visible.maxY { rect.origin.y = s.visible.maxY - rect.height }
        if rect.minY < s.visible.minY { rect.origin.y = s.visible.minY }
        return rect
    }

    static func screen(for frame: CGRect, screens: [ScreenSpec]) -> ScreenSpec? {
        var best: (ScreenSpec, CGFloat)?
        for s in screens {
            let i = s.frame.intersection(frame)
            let area = i.isNull ? 0 : i.width * i.height
            if area > (best?.1 ?? 0) { best = (s, area) }
        }
        return best?.0 ?? screens.first
    }

    static func fromFrame(_ frame: CGRect, decoration: CGFloat, maximized: Bool, screens: [ScreenSpec]) -> PixelBounds? {
        guard let s = screen(for: frame, screens: screens) else { return nil }
        let top = topLeft(frame, primaryHeight: primaryHeight(screens))
        return PixelBounds(
            x: Int((top.minX * s.scale).rounded()),
            y: Int((top.minY * s.scale).rounded()),
            width: Int((frame.width * s.scale).rounded()),
            height: Int(((frame.height - decoration) * s.scale).rounded()),
            maximized: maximized
        )
    }

    static func clamp(_ size: CGSize, min lo: CGSize, in visible: CGSize?) -> CGSize {
        var w = max(size.width, lo.width)
        var h = max(size.height, lo.height)
        if let v = visible {
            w = min(w, max(v.width, lo.width))
            h = min(h, max(v.height, lo.height))
        }
        return CGSize(width: w, height: h)
    }
}

enum WindowSpec {
    static let main = CGSize(width: 1360, height: 860)
    static let mainMin = CGSize(width: 420, height: 480)
    static let compact = CGSize(width: 440, height: 720)
    static let compactMin = CGSize(width: 320, height: 360)
    static let settings = CGSize(width: 1040, height: 760)
    static let settingsMin = CGSize(width: 560, height: 420)
    static let settingsSizeKey = "ccm.settings.size"
}
