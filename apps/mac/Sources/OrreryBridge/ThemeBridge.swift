import Foundation
@preconcurrency import OrreryFFI

public typealias TokensDto = OrreryFFI.TokensDto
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
