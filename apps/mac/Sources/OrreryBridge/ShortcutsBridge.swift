import Foundation
@preconcurrency import OrreryFFI

public typealias ShortcutRowDto = OrreryFFI.ShortcutRowDto
public typealias ShortcutGroupDto = OrreryFFI.ShortcutGroupDto
public typealias ShortcutSetDto = OrreryFFI.ShortcutSetDto
public typealias ShortcutMatchDto = OrreryFFI.ShortcutMatchDto

public struct ChordMods: OptionSet, Sendable {
    public let rawValue: UInt8
    public init(rawValue: UInt8) { self.rawValue = rawValue }
    public static let control = ChordMods(rawValue: 1)
    public static let option = ChordMods(rawValue: 2)
    public static let shift = ChordMods(rawValue: 4)
    public static let command = ChordMods(rawValue: 8)
}

public enum ShortcutsBridge {
    public static let storeKey = "ccm.shortcuts"

    public static func groups(_ overrides: String?) -> [ShortcutGroupDto] { OrreryFFI.shortcutGroups(overridesJson: overrides) }

    public static func rebindable(_ overrides: String?) -> [ShortcutRowDto] { OrreryFFI.shortcutRebindableRows(overridesJson: overrides) }

    public static func set(_ overrides: String?, id: String, keys: [String]) -> ShortcutSetDto {
        OrreryFFI.shortcutSet(overridesJson: overrides, id: id, keys: keys)
    }

    public static func validate(_ overrides: String?, id: String, keys: [String]) -> ShortcutSetDto {
        OrreryFFI.shortcutValidate(overridesJson: overrides, id: id, keys: keys)
    }

    public static func reset(_ overrides: String?, id: String?) -> String? { OrreryFFI.shortcutReset(overridesJson: overrides, id: id) }

    public static func normalized(_ overrides: String?) -> String? { OrreryFFI.shortcutOverridesNormalized(overridesJson: overrides) }

    public static func chord(keyCode: UInt16, mods: ChordMods) -> [String]? {
        OrreryFFI.shortcutChordFromMac(keyCode: keyCode, ctrl: mods.contains(.control), alt: mods.contains(.option), shift: mods.contains(.shift), cmd: mods.contains(.command))
    }

    public static func match(_ overrides: String?, keyCode: UInt16, mods: ChordMods) -> ShortcutMatchDto? {
        OrreryFFI.shortcutMatch(overridesJson: overrides, keyCode: keyCode, ctrl: mods.contains(.control), alt: mods.contains(.option), shift: mods.contains(.shift), cmd: mods.contains(.command))
    }

    public static func format(_ keys: [String]) -> [String] { OrreryFFI.shortcutFormat(keys: keys) }

    public static func wrapIndex(at: Int, step: Int, count: Int) -> Int {
        Int(OrreryFFI.wrapIndex(at: Int64(at), step: Int64(step), count: Int64(count)))
    }
}

extension ShortcutsBridge {
    public static let changed = Notification.Name("orrery.shortcuts.changed")

    public static func stored(_ defaults: UserDefaults = .standard) -> String? {
        normalized(defaults.string(forKey: storeKey))
    }

    public static func save(_ json: String?, defaults: UserDefaults = .standard) {
        if let json { defaults.set(json, forKey: storeKey) } else { defaults.removeObject(forKey: storeKey) }
        NotificationCenter.default.post(name: changed, object: nil)
    }
}
