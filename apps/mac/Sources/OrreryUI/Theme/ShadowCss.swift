import SwiftUI

public struct ShadowLayer: Sendable, Equatable {
    public var x: Double
    public var y: Double
    public var blur: Double
    public var spread: Double
    public var color: RGBA

    public init(x: Double, y: Double, blur: Double, spread: Double, color: RGBA) {
        self.x = x
        self.y = y
        self.blur = blur
        self.spread = spread
        self.color = color
    }

    public var isRing: Bool { blur == 0 && x == 0 && y == 0 && spread > 0 }
}

public enum ShadowCss {
    public static func parse(_ css: String) -> [ShadowLayer] {
        splitTop(css, separator: ",").compactMap(layer)
    }

    static func layer(_ text: String) -> ShadowLayer? {
        var lengths: [Double] = []
        var color: RGBA?
        for token in splitTop(text, separator: " ") {
            if token == "inset" { return nil }
            if let c = parseColor(token) {
                color = c
            } else if let n = length(token) {
                lengths.append(n)
            } else {
                return nil
            }
        }
        guard let color, lengths.count >= 2, lengths.count <= 4 else { return nil }
        return ShadowLayer(
            x: lengths[0], y: lengths[1],
            blur: lengths.count > 2 ? lengths[2] : 0,
            spread: lengths.count > 3 ? lengths[3] : 0,
            color: color
        )
    }

    static func length(_ token: String) -> Double? {
        let t = token.hasSuffix("px") ? String(token.dropLast(2)) : token
        return Double(t)
    }

    static func parseColor(_ token: String) -> RGBA? {
        if token.hasPrefix("#") { return hex(String(token.dropFirst())) }
        guard let open = token.firstIndex(of: "("), token.hasSuffix(")") else { return nil }
        let name = token[..<open]
        guard name == "rgb" || name == "rgba" else { return nil }
        let body = token[token.index(after: open)..<token.index(before: token.endIndex)]
        let parts = body.split(whereSeparator: { $0 == " " || $0 == "," || $0 == "/" }).map(String.init)
        guard parts.count == 3 || parts.count == 4 else { return nil }
        let rgb = parts.prefix(3).compactMap(Double.init)
        guard rgb.count == 3 else { return nil }
        let alpha = parts.count == 4 ? alphaValue(parts[3]) : 1
        guard let alpha else { return nil }
        let c = rgb.map { min(max($0, 0), 255) / 255 }
        return RGBA(0, alpha: alpha).replacing(r: c[0], g: c[1], b: c[2])
    }

    static func alphaValue(_ text: String) -> Double? {
        if text.hasSuffix("%") { return Double(text.dropLast()).map { min(max($0 / 100, 0), 1) } }
        return Double(text).map { min(max($0, 0), 1) }
    }

    static func hex(_ h: String) -> RGBA? {
        guard let v = UInt32(h, radix: 16) else { return nil }
        switch h.count {
        case 6: return RGBA(v)
        case 8: return RGBA(rgba8: v)
        default: return nil
        }
    }

    static func splitTop(_ text: String, separator: Character) -> [String] {
        var out: [String] = []
        var depth = 0
        var cur = ""
        for ch in text {
            if ch == "(" { depth += 1 }
            if ch == ")" { depth -= 1 }
            if ch == separator && depth == 0 {
                let t = cur.trimmingCharacters(in: .whitespaces)
                if !t.isEmpty { out.append(t) }
                cur = ""
            } else {
                cur.append(ch)
            }
        }
        let t = cur.trimmingCharacters(in: .whitespaces)
        if !t.isEmpty { out.append(t) }
        return out
    }
}

extension RGBA {
    func replacing(r: Double, g: Double, b: Double) -> RGBA {
        var c = self
        c.r = r
        c.g = g
        c.b = b
        return c
    }
}
