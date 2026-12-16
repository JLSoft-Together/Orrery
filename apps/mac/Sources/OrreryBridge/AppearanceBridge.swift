import Foundation
@preconcurrency import OrreryFFI

public typealias CustomThemeDto = OrreryFFI.CustomThemeDto
public typealias CustomPatchDto = OrreryFFI.CustomPatchDto
public typealias PaletteSeedDto = OrreryFFI.PaletteSeedDto
public typealias RandomPaletteDto = OrreryFFI.RandomPaletteDto
public typealias RandomPinDto = OrreryFFI.RandomPinDto

public enum AppearanceBridge {
    public static func customInfo(_ json: String?) -> CustomThemeDto { OrreryFFI.themeCustomInfo(json: json) }

    public static func customSeed(_ palette: String, current: String?) -> CustomThemeDto {
        OrreryFFI.themeCustomSeed(paletteId: palette, json: current)
    }

    public static func customEdit(_ json: String?, accent: String? = nil, glowA: String? = nil, glowB: String? = nil, tint: String? = nil, autoGlow: Bool? = nil, clarity: Double? = nil) -> CustomThemeDto {
        OrreryFFI.themeCustomEdit(json: json, patch: CustomPatchDto(accent: accent, glowA: glowA, glowB: glowB, tint: tint, autoGlow: autoGlow, clarity: clarity))
    }

    public static func customCommit(_ json: String?, hex: String) -> CustomThemeDto {
        OrreryFFI.themeCustomCommitRecent(json: json, hex: hex)
    }

    public static func paletteSeeds() -> [PaletteSeedDto] { OrreryFFI.themePaletteSeeds() }

    public static func randomInfo(_ json: String?) -> RandomPaletteDto { OrreryFFI.themeRandomInfo(json: json) }
    public static func randomLaunch(_ json: String?) -> RandomPaletteDto { OrreryFFI.themeRandomLaunch(json: json) }
    public static func randomReshuffle(_ json: String?) -> RandomPaletteDto { OrreryFFI.themeRandomReshuffle(json: json) }
    public static func randomHold(_ json: String?) -> RandomPaletteDto { OrreryFFI.themeRandomHold(json: json) }
    public static func randomPick(_ json: String?, seed: UInt32) -> RandomPaletteDto { OrreryFFI.themeRandomPick(json: json, seed: seed) }
    public static func randomDrop(_ json: String?, seed: UInt32) -> RandomPaletteDto { OrreryFFI.themeRandomDrop(json: json, seed: seed) }
}
