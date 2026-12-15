import AppKit
import CoreText

public enum FontRegistry {
    public static let codeFamily = "JetBrains Mono"
    static let codeFiles = [
        "jetbrains-mono-latin-wght-normal",
        "jetbrains-mono-latin-ext-wght-normal",
        "jetbrains-mono-vietnamese-wght-normal",
    ]

    nonisolated(unsafe) private static var cascade: [CTFontDescriptor] = []
    nonisolated(unsafe) private static var primary: CTFontDescriptor?
    private static let lock = NSLock()

    public static func registerBundled() {
        lock.lock()
        defer { lock.unlock() }
        guard primary == nil else { return }
        var descriptors: [CTFontDescriptor] = []
        for name in codeFiles {
            guard let url = Bundle.module.url(forResource: name, withExtension: "woff2") else { continue }
            let list = CTFontManagerCreateFontDescriptorsFromURL(url as CFURL) as? [CTFontDescriptor] ?? []
            if let first = list.first { descriptors.append(first) }
        }
        guard let first = descriptors.first else { return }
        primary = first
        let fallbacks = ["SF Mono", "Menlo"].map { CTFontDescriptorCreateWithNameAndSize($0 as CFString, 0) }
        cascade = Array(descriptors.dropFirst()) + fallbacks
    }

    public static var isBundledCodeFontReady: Bool {
        lock.lock()
        defer { lock.unlock() }
        return primary != nil
    }

    public static func codeFont(size: CGFloat, weight: NSFont.Weight = .regular) -> NSFont {
        registerBundled()
        lock.lock()
        let base = primary
        let list = cascade
        lock.unlock()
        guard let base else { return NSFont.monospacedSystemFont(ofSize: size, weight: weight) }
        let traits: [CFString: Any] = [kCTFontWeightTrait: weight.rawValue]
        let attrs: [CFString: Any] = [kCTFontCascadeListAttribute: list, kCTFontTraitsAttribute: traits]
        let desc = CTFontDescriptorCreateCopyWithAttributes(base, attrs as CFDictionary)
        return CTFontCreateWithFontDescriptor(desc, size, nil) as NSFont
    }
}
