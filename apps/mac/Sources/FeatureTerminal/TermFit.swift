import AppKit
import CoreText
import OrreryUI

enum TermFit {
    private static let lock = NSLock()
    nonisolated(unsafe) private static var cache: [String: CGFloat] = [:]
    nonisolated(unsafe) private static var computedCount = 0

    static var computed: Int {
        lock.lock()
        defer { lock.unlock() }
        return computedCount
    }

    static func cachedSpacing(for font: NSFont) -> CGFloat {
        let key = "\(font.fontName)|\(font.pointSize)"
        lock.lock()
        defer { lock.unlock() }
        if let hit = cache[key] { return hit }
        let value = spacing(for: font)
        computedCount += 1
        cache[key] = value
        return value
    }

    static func spacing(top: CGFloat, bottom: CGFloat, ascent: CGFloat, descent: CGFloat, leading: CGFloat) -> CGFloat {
        let natural = ceil(ascent + descent + leading)
        let unscaled = ascent + descent + leading
        let steps = Int(((Dim.TermFit.maxSpacing - Dim.TermFit.spacingUnset) / Dim.TermFit.step).rounded())
        for i in 0...steps {
            let s = Dim.TermFit.spacingUnset + CGFloat(i) * Dim.TermFit.step
            let cell = ceil(unscaled * s)
            let base = ceil(descent + leading) + floor((cell - natural) / 2)
            if base + top <= cell, base + bottom >= 0 { return s }
        }
        return Dim.TermFit.maxSpacing
    }

    static func spacing(for font: NSFont, probe: String = Dim.TermFit.probe) -> CGFloat {
        let ct = font as CTFont
        var top = -CGFloat.infinity
        var bottom = CGFloat.infinity
        for scalar in probe.unicodeScalars {
            var chars = Array(String(scalar).utf16)
            var glyphs = [CGGlyph](repeating: 0, count: chars.count)
            guard CTFontGetGlyphsForCharacters(ct, &chars, &glyphs, chars.count) else { continue }
            var rect = CGRect.zero
            CTFontGetBoundingRectsForGlyphs(ct, .horizontal, &glyphs, &rect, 1)
            top = max(top, rect.maxY)
            bottom = min(bottom, rect.minY)
        }
        guard top.isFinite, bottom.isFinite else { return Dim.TermFit.spacingUnset }
        return spacing(top: top, bottom: bottom, ascent: CTFontGetAscent(ct), descent: CTFontGetDescent(ct), leading: CTFontGetLeading(ct))
    }
}
