import Foundation
import OrreryBridge

public struct ThemeVariant: Sendable, Hashable, Identifiable {
    public let key: String
    public let theme: String
    public let isDark: Bool
    public let kind: String
    public let name: String?
    public let displayName: String
    public let nameKey: String?
    public let stars: Bool
    public let isDefault: Bool

    public var id: String { key }
}

public enum ThemeCatalog {
    public static let variants: [ThemeVariant] = ThemeBridge.variants().map {
        ThemeVariant(key: $0.key, theme: $0.theme, isDark: $0.dark, kind: $0.kind, name: $0.name, displayName: $0.label, nameKey: $0.nameKey, stars: $0.stars, isDefault: $0.isDefault)
    }

    private static let index: [String: ThemeVariant] = Dictionary(uniqueKeysWithValues: variants.map { ($0.key, $0) })

    public static func variant(_ key: String) -> ThemeVariant? { index[key] }

    public static func variantKey(_ raw: String) -> String? { ThemeBridge.variantKey(raw) }

    public static func resolve(_ id: ThemeId, custom: String? = nil, random: String? = nil) -> TokensDto {
        ThemeBridge.resolve(key: id.rawValue, custom: custom, random: random) ?? ThemeBridge.resolve(key: "orrery-dark", custom: nil, random: nil)!
    }

    private static let lock = NSLock()
    nonisolated(unsafe) private static var cache: [String: (TokensDto, Palette)] = [:]

    static func entry(_ id: ThemeId) -> (TokensDto, Palette) {
        lock.lock()
        defer { lock.unlock() }
        if let hit = cache[id.rawValue] { return hit }
        let tokens = resolve(id)
        let made = (tokens, Palette(id: id, tokens: tokens))
        cache[id.rawValue] = made
        return made
    }

    nonisolated(unsafe) private static var shapes: [String: ThemeShape] = [:]

    public static func shape(for id: ThemeId) -> ThemeShape {
        lock.lock()
        defer { lock.unlock() }
        if let hit = shapes[id.rawValue] { return hit }
        let made = ThemeShape(ThemeBridge.shape(key: id.rawValue))
        shapes[id.rawValue] = made
        return made
    }

    public static func tokens(for id: ThemeId) -> TokensDto { entry(id).0 }

    public static func palette(for id: ThemeId) -> Palette { entry(id).1 }
}
