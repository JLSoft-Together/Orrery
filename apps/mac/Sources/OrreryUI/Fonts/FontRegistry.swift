import AppKit
import CoreText

public enum FontRegistry {
    public static let codeFamily = "JetBrains Mono"
    public static let defaultCodeId = "jetbrains-mono"
    static let weightTag = 0x7767_6874

    nonisolated(unsafe) private static var fonts: [BundledFont] = []
    nonisolated(unsafe) private static var registered = false
    private static let lock = NSLock()

    public static func registerBundled(directory: URL? = nil) {
        lock.lock()
        defer { lock.unlock() }
        guard !registered, let dir = directory ?? FontCatalog.directory() else { return }
        fonts = FontCatalog.load(from: dir)
        let urls = fonts.flatMap(\.files).map { dir.appendingPathComponent($0.file) as CFURL }
        CTFontManagerRegisterFontsForURLs(urls as CFArray, .process, nil)
        registered = !fonts.isEmpty
    }

    public static var isBundledCodeFontReady: Bool {
        registerBundled()
        lock.lock()
        defer { lock.unlock() }
        return fonts.contains { $0.id == defaultCodeId }
    }

    public static var bundled: [BundledFont] {
        registerBundled()
        lock.lock()
        defer { lock.unlock() }
        return fonts
    }

    public static func entry(_ id: String) -> BundledFont? {
        bundled.first { $0.id == id }
    }

    public static func isInstalled(family: String) -> Bool {
        registerBundled()
        return NSFontManager.shared.availableFontFamilies.contains(family)
    }

    public static func cssWeight(_ w: NSFont.Weight) -> Int {
        let table: [(NSFont.Weight, Int)] = [(.ultraLight, 100), (.thin, 200), (.light, 300), (.regular, 400), (.medium, 500), (.semibold, 600), (.bold, 700), (.heavy, 800), (.black, 900)]
        return table.min { abs($0.0.rawValue - w.rawValue) < abs($1.0.rawValue - w.rawValue) }?.1 ?? 400
    }

    public static func font(id: String, size: CGFloat, weight: Int = 400) -> NSFont? {
        guard let e = entry(id), let f = e.file(for: weight) else { return nil }
        let base = CTFontDescriptorCreateWithNameAndSize(f.postscript as CFString, size)
        guard e.variable else { return CTFontCreateWithFontDescriptor(base, size, nil) as NSFont }
        let attrs: [CFString: Any] = [kCTFontVariationAttribute: [weightTag: e.clamp(weight)]]
        let desc = CTFontDescriptorCreateCopyWithAttributes(base, attrs as CFDictionary)
        return CTFontCreateWithFontDescriptor(desc, size, nil) as NSFont
    }

    public static func variationWeight(_ font: NSFont) -> Double? {
        if let v = CTFontCopyVariation(font as CTFont) as? [Int: Double], let w = v[weightTag] { return w }
        let axes = CTFontCopyVariationAxes(font as CTFont) as? [[CFString: Any]] ?? []
        let axis = axes.first { ($0[kCTFontVariationAxisIdentifierKey] as? Int) == weightTag }
        return axis?[kCTFontVariationAxisDefaultValueKey] as? Double
    }

    public static func hasGlyphs(_ font: NSFont, _ text: String) -> Bool {
        text.unicodeScalars.filter { !$0.properties.isWhitespace }.allSatisfy { s in
            let units = Array(String(s).utf16)
            var glyphs = [CGGlyph](repeating: 0, count: units.count)
            return CTFontGetGlyphsForCharacters(font as CTFont, units, &glyphs, units.count) && glyphs.allSatisfy { $0 != 0 }
        }
    }

    public static func codeFont(size: CGFloat, weight: NSFont.Weight = .regular, id: String = defaultCodeId) -> NSFont {
        registerBundled()
        guard let base = font(id: id, size: size, weight: cssWeight(weight)) ?? font(id: defaultCodeId, size: size, weight: cssWeight(weight)) else {
            return NSFont.monospacedSystemFont(ofSize: size, weight: weight)
        }
        let fallbacks = ["SF Mono", "Menlo"].map { CTFontDescriptorCreateWithNameAndSize($0 as CFString, 0) }
        let desc = CTFontDescriptorCreateCopyWithAttributes(CTFontCopyFontDescriptor(base as CTFont), [kCTFontCascadeListAttribute: fallbacks] as CFDictionary)
        return CTFontCreateWithFontDescriptor(desc, size, nil) as NSFont
    }

    public static func uiFont(id: String, size: CGFloat, weight: NSFont.Weight = .regular) -> NSFont {
        registerBundled()
        return font(id: id, size: size, weight: cssWeight(weight)) ?? NSFont.systemFont(ofSize: size, weight: weight)
    }
}
