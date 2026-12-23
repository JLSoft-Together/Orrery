import Foundation
import OrreryBridge
import OrreryUI

enum LegacySeed {
    static let doneKey = "ccm.mac.legacySeed.v1"
    static let copied = ["ccm.setupDone", "ccm.tourDone", "ccm.tourWorkspaceDone", ChangelogBridge.seenKey]
    static let textMax = 256

    static func pending(_ defaults: UserDefaults) -> Bool { !defaults.bool(forKey: doneKey) }

    static func finish(_ defaults: UserDefaults) { defaults.set(true, forKey: doneKey) }

    static func apply(_ values: [String: String], to defaults: UserDefaults) {
        func free(_ key: String) -> Bool { defaults.object(forKey: key) == nil }
        if free(Prefs.language), let language = values["ccm.locale"].flatMap(AppLanguage.init(rawValue:)), language != .system {
            defaults.set(language.rawValue, forKey: Prefs.language)
        }
        if free(ThemeStore.prefKey), free(ThemeStore.followKey) {
            let follow = values["ccm.themeFollow"] == "1"
            let base = follow ? values["ccm.themeBase"].flatMap(ThemeId.init(resolving:)) : nil
            if let theme = base ?? values["ccm.theme"].flatMap(ThemeId.init(resolving:)) {
                defaults.set(theme.rawValue, forKey: ThemeStore.prefKey)
                if follow { defaults.set(true, forKey: ThemeStore.followKey) }
            }
        }
        for key in copied {
            if free(key), let value = values[key], !value.isEmpty, value.utf8.count <= textMax { defaults.set(value, forKey: key) }
        }
        finish(defaults)
    }
}
