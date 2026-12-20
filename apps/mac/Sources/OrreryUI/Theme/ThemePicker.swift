import Foundation
import AppKit
import OrreryBridge

public enum ThemeMode: String, Sendable, CaseIterable {
    case system, light, dark
}

public struct ThemeCard: Sendable, Hashable, Identifiable {
    public let theme: String
    public let kind: String
    public let keys: [String]
    public var id: String { theme }
    public var isLegacy: Bool { kind == "legacy" }
    public var stars: Bool { keys.compactMap { ThemeCatalog.variant($0) }.contains { $0.stars } }
}

public enum ThemePicker {
    public static let customTheme = "custom"
    public static let randomTheme = "random"
    public static let defaultTheme = "neutral"

    public static let cards: [ThemeCard] = {
        var order: [String] = []
        var map: [String: [ThemeVariant]] = [:]
        for v in ThemeCatalog.variants {
            if map[v.theme] == nil { order.append(v.theme) }
            map[v.theme, default: []].append(v)
        }
        let first = order.filter { $0 == defaultTheme } + order.filter { $0 != defaultTheme }
        return first.map { t in ThemeCard(theme: t, kind: map[t]![0].kind, keys: map[t]!.map(\.key)) }
    }()

    public static var mainCards: [ThemeCard] { cards.filter { !$0.isLegacy } }
    public static var legacyCards: [ThemeCard] { cards.filter(\.isLegacy) }

    public static func key(theme: String, dark: Bool) -> String? {
        let vs = ThemeCatalog.variants.filter { $0.theme == theme }
        return (vs.first { $0.isDark == dark } ?? vs.first)?.key
    }

    public static func hasScheme(theme: String, dark: Bool) -> Bool {
        ThemeCatalog.variants.contains { $0.theme == theme && $0.isDark == dark }
    }

    public static func pairKey(_ key: String, dark: Bool) -> String? {
        guard let v = ThemeCatalog.variant(key) else { return nil }
        if v.isDark == dark { return key }
        if v.kind != "legacy" { return hasScheme(theme: v.theme, dark: dark) ? self.key(theme: v.theme, dark: dark) : nil }
        let candidate: String
        if key == "dark" { candidate = "light" }
        else if key == "light" { candidate = "dark" }
        else if key.hasSuffix("-light") { candidate = String(key.dropLast(6)) + "-dark" }
        else if key.hasSuffix("-dark") { candidate = String(key.dropLast(5)) + "-light" }
        else { return nil }
        return ThemeCatalog.variant(candidate) == nil ? nil : candidate
    }

    public static func systemIsDark() -> Bool {
        UserDefaults.standard.string(forKey: "AppleInterfaceStyle") == "Dark"
    }

    public static func cardKey(_ card: ThemeCard, dark: Bool) -> String {
        key(theme: card.theme, dark: dark) ?? card.keys[0]
    }

    public static func isActive(_ card: ThemeCard, current: ThemeId) -> Bool {
        card.keys.contains(current.rawValue)
    }

    public static func modeAvailable(_ mode: ThemeMode, current: ThemeId) -> Bool {
        switch mode {
        case .system: true
        case .light: pairKey(current.rawValue, dark: false) != nil
        case .dark: pairKey(current.rawValue, dark: true) != nil
        }
    }
}

extension ThemeStore {
    public var mode: ThemeMode { followSystem ? .system : (id.variant.isDark ? .dark : .light) }

    public func setMode(_ m: ThemeMode) {
        switch m {
        case .system:
            followSystem = true
            applySystem()
        case .light, .dark:
            followSystem = false
            if let k = ThemePicker.pairKey(id.rawValue, dark: m == .dark), let next = ThemeId(rawValue: k), next != id { id = next }
        }
    }

    func applySystem() {
        guard followSystem else { return }
        systemDark = ThemePicker.systemIsDark()
        if let k = ThemePicker.pairKey(id.rawValue, dark: systemDark), let next = ThemeId(rawValue: k), next != id { id = next }
    }

    public func pick(_ card: ThemeCard) {
        let dark = followSystem ? ThemePicker.systemIsDark() : id.variant.isDark
        guard let next = ThemeId(rawValue: ThemePicker.cardKey(card, dark: dark)) else { return }
        prepare(card.theme)
        if next != id { id = next }
    }

    func prepare(_ theme: String) {
        if theme == ThemePicker.customTheme, customJson == nil { customJson = AppearanceBridge.customInfo(nil).json }
        if theme == ThemePicker.randomTheme, randomJson == nil { randomJson = AppearanceBridge.randomLaunch(nil).json }
    }

    public var custom: CustomThemeDto { AppearanceBridge.customInfo(customJson) }

    public func editCustom(accent: String? = nil, glowA: String? = nil, glowB: String? = nil, tint: String? = nil, autoGlow: Bool? = nil) {
        customJson = AppearanceBridge.customEdit(customJson, accent: accent, glowA: glowA, glowB: glowB, tint: tint, autoGlow: autoGlow).json
    }

    public func commitCustom(_ hex: String) {
        customJson = AppearanceBridge.customCommit(customJson, hex: hex).json
    }

    public func resetCustom(seed: String? = nil) {
        customJson = AppearanceBridge.customSeed(seed ?? custom.seed, current: customJson).json
    }

    public var random: RandomPaletteDto { AppearanceBridge.randomInfo(randomJson) }

    public func reshuffleRandom() { randomJson = AppearanceBridge.randomReshuffle(randomJson).json }
    public func holdRandom() { randomJson = AppearanceBridge.randomHold(randomJson).json }
    public func pickRandom(_ seed: UInt32) { randomJson = AppearanceBridge.randomPick(randomJson, seed: seed).json }
    public func dropRandom(_ seed: UInt32) { randomJson = AppearanceBridge.randomDrop(randomJson, seed: seed).json }
}
