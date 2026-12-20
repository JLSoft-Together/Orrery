import Foundation
import OrreryBridge

public struct ThemeId: Sendable, Hashable, Identifiable, RawRepresentable, CaseIterable {
    public let rawValue: String

    public init?(rawValue: String) {
        guard ThemeCatalog.variant(rawValue) != nil else { return nil }
        self.rawValue = rawValue
    }

    init(known: String) {
        rawValue = known
    }

    public init?(resolving raw: String) {
        guard let key = ThemeCatalog.variantKey(raw) else { return nil }
        rawValue = key
    }

    public static let orreryLight = ThemeId(known: "orrery-light")
    public static let orreryDark = ThemeId(known: "orrery-dark")
    public static let galaxy = ThemeId(known: "galaxy")
    public static let neutralLight = ThemeId(known: "neutral-light")
    public static let neutralDark = ThemeId(known: "neutral-dark")

    public static func neutral(dark: Bool) -> ThemeId { dark ? .neutralDark : .neutralLight }
    public static let core: [ThemeId] = [.orreryLight, .orreryDark, .galaxy]

    public static var allCases: [ThemeId] { ThemeCatalog.variants.map { ThemeId(known: $0.key) } }

    public var id: String { rawValue }

    public var isCore: Bool { Self.core.contains(self) }

    public var variant: ThemeVariant { ThemeCatalog.variant(rawValue) ?? ThemeCatalog.variants[0] }

    public var labelKey: String {
        switch rawValue {
        case "orrery-light": "theme.orreryLight"
        case "orrery-dark": "theme.orreryDark"
        case "galaxy": "theme.galaxy"
        default: "theme.generic"
        }
    }

    public var label: String { isCore ? L.s(labelKey) : variant.displayName }

    public var palette: Palette { ThemeCatalog.palette(for: self) }

    public var tokens: TokensDto { ThemeCatalog.tokens(for: self) }
}
