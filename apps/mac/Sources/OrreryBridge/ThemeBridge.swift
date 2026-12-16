import Foundation
@preconcurrency import OrreryFFI

public typealias TokensDto = OrreryFFI.TokensDto
public typealias ShapeDto = OrreryFFI.ShapeDto
public typealias ChromeDto = OrreryFFI.ChromeDto
public typealias PaneDto = OrreryFFI.PaneDto
public typealias ThemeVariantDto = OrreryFFI.ThemeVariantDto

public enum ThemeBridge {
    public static func variants() -> [ThemeVariantDto] {
        OrreryFFI.themeVariants()
    }

    public static func variantKey(_ id: String) -> String? {
        OrreryFFI.themeVariantKey(id: id)
    }

    public static func resolve(key: String, custom: String?, random: String?) -> TokensDto? {
        OrreryFFI.themeResolve(key: key, customJson: custom, randomJson: random)
    }
}

extension ThemeBridge {
    public static func shape(key: String) -> ShapeDto {
        OrreryFFI.themeShape(key: key)
    }

    public static func chrome(key: String, custom: String?, random: String?) -> ChromeDto? {
        OrreryFFI.themeChrome(key: key, customJson: custom, randomJson: random)
    }

    public static func pane(key: String) -> PaneDto {
        OrreryFFI.themePane(key: key)
    }
}

public struct CoreZoomStore: Sendable {
    private let dataDir: String

    public init(dataDir: String) {
        self.dataDir = dataDir
    }

    public func load() -> Double {
        OrreryFFI.appearanceZoom(dataDir: dataDir)
    }

    @discardableResult
    public func save(_ level: Double) -> Double {
        OrreryFFI.setAppearanceZoom(dataDir: dataDir, level: level)
    }
}
