import Foundation
import OrreryBridge
import OrreryUI

public enum PagePrefs {
    public static let windowsKey = "ccm.native.win.prefs"
    static let textMax = 4096
    static let customMax = 2048

    enum Codec: Sendable {
        case marker(Bool)
        case boolean(Bool)
        case pref(PrefKind, String)
        case number(ClosedRange<Int>, Int)
        case optional(@Sendable (String) -> String?)
        case tips
    }

    struct Item: Sendable {
        let name: String
        let store: String
        let codec: Codec

        init(_ name: String, _ store: String, _ codec: Codec) {
            self.name = name
            self.store = store
            self.codec = codec
        }
    }

    enum Change {
        case set(Any)
        case remove
    }

    static func items() -> [Item] {
        var out: [Item] = [
            Item("ccm.theme", ThemeStore.prefKey, .optional { ThemeId(resolving: $0)?.rawValue }),
            Item("ccm.themeFollow", ThemeStore.followKey, .boolean(false)),
            Item("ccm.locale", Prefs.language, .pref(.choice(AppLanguage.allCases.map(\.rawValue), AppLanguage.system.rawValue), AppLanguage.system.rawValue)),
            Item("ccm.font.ui", ThemeStore.uiFontKey, .optional { Fonts.isValid(.ui, $0) ? $0 : nil }),
            Item("ccm.font.code", ThemeStore.codeFontKey, .optional { Fonts.isValid(.code, $0) ? $0 : nil }),
            Item(Density.key, Density.key, .optional { Density(rawValue: $0)?.rawValue }),
            Item(ThemeStore.clearTermKey, ThemeStore.clearTermKey, .marker(false)),
            Item(ThemeStore.starsPanelsKey, ThemeStore.starsPanelsKey, .marker(false)),
            Item(ThemeStore.starsKey, ThemeStore.starsKey, .marker(true)),
            Item(ThemeStore.motionKey, ThemeStore.motionKey, .optional { MotionMode(rawValue: $0)?.rawValue }),
            Item(ThemeStore.customKey, ThemeStore.customKey, .optional { jsonObject($0, keys: ["seed", "accent"]) }),
            Item(ThemeStore.randomKey, ThemeStore.randomKey, .optional { jsonObject($0, keys: []) }),
            Item("ccm.footerSys", "ccm.footerSys", .boolean(true)),
            Item("ccm.next.paletteViewAll", "ccm.next.paletteViewAll", .marker(false)),
            Item("ccm.termFontSize", Prefs.terminalFontSize, .number(SettingsModel.fontRange, Prefs.terminalFontSizeDefault)),
            Item("ccm.codeWrap", Prefs.codeWrap, .boolean(true)),
            Item("ccm.defaultAgent", Prefs.launchAgent, .pref(.choice(LaunchAgent.allCases.map(\.rawValue), LaunchAgent.claude.rawValue), LaunchAgent.claude.rawValue)),
            Item("ccm.queueAuto", SettingsPrefs.queueAutoFill, .boolean(true)),
            Item(ShortcutsBridge.storeKey, ShortcutsBridge.storeKey, .optional { ShortcutsBridge.normalized($0) }),
        ]
        for d in PrefDefs.all where d.id != "secretGuard" {
            let store = SettingsPrefStore.legacyKeys[d.id] ?? d.key
            switch d.kind {
            case .flag(let on) where d.id == "tips":
                out.append(Item("ccm.tips.enabled", store, on ? .tips : .marker(false)))
            case .flag(let on):
                out.append(Item(d.key, store, SettingsPrefStore.legacyKeys[d.id] != nil ? .boolean(on) : .marker(on)))
            case .choice(_, let fallback), .time(let fallback):
                out.append(Item(d.key, store, .pref(d.kind, fallback)))
            case .count(_, let fallback):
                out.append(Item(d.key, store, .pref(d.kind, String(fallback))))
            }
        }
        return out
    }

    private static func jsonObject(_ raw: String, keys: [String]) -> String? {
        guard raw.count <= customMax, let data = raw.data(using: .utf8),
              let object = (try? JSONDecoder().decode(JSONValue.self, from: data))?.object,
              keys.allSatisfy({ object[$0]?.string != nil }) else { return nil }
        return raw
    }

    private static func read(_ item: Item, _ defaults: UserDefaults) -> String {
        let stored = defaults.object(forKey: item.store)
        let text = stored as? String
        switch item.codec {
        case .marker(let on):
            return text == "1" || text == "0" ? text ?? "" : (on ? "1" : "0")
        case .boolean(let on):
            return (stored as? Bool ?? on) ? "1" : "0"
        case .pref(let kind, let fallback):
            return text.flatMap { PrefDefs.valid(kind, $0) ? $0 : nil } ?? fallback
        case .number(let range, let fallback):
            return String((stored as? Int).flatMap { range.contains($0) ? $0 : nil } ?? fallback)
        case .optional(let normalize):
            return text.flatMap(normalize) ?? ""
        case .tips:
            return TipsBridge.isOff(text) ? "0" : "1"
        }
    }

    private static func change(_ item: Item, _ raw: String, _ defaults: UserDefaults) -> Change? {
        guard raw.utf8.count <= textMax else { return nil }
        let flag: Bool? = raw == "1" ? true : raw == "0" ? false : nil
        switch item.codec {
        case .marker:
            return flag == nil ? nil : .set(raw)
        case .boolean:
            return flag.map { .set($0) }
        case .pref(let kind, _):
            return PrefDefs.valid(kind, raw) ? .set(raw) : nil
        case .number(let range, _):
            return Int(raw).flatMap { range.contains($0) ? .set($0) : nil }
        case .optional(let normalize):
            return raw.isEmpty ? .remove : normalize(raw).map { .set($0) }
        case .tips:
            return flag.map { .set(TipsBridge.withOff(defaults.string(forKey: item.store), off: !$0)) }
        }
    }

    public static func export(_ defaults: UserDefaults) -> String? {
        let values = Dictionary(uniqueKeysWithValues: items().map { ($0.name, read($0, defaults)) })
        guard let data = try? JSONEncoder().encode(values) else { return nil }
        return String(data: data, encoding: .utf8)
    }

    @discardableResult
    public static func apply(_ local: [String: String], to defaults: UserDefaults) -> Int {
        let values = fromWindows(local[windowsKey]).merging(local) { _, explicit in explicit }
        var applied = 0
        for item in items() {
            guard let raw = values[item.name], let next = change(item, raw, defaults) else { continue }
            switch next {
            case .set(let value): defaults.set(value, forKey: item.store)
            case .remove: defaults.removeObject(forKey: item.store)
            }
            applied += 1
        }
        return applied
    }

    static func fromWindows(_ raw: String?) -> [String: String] {
        guard let data = raw?.data(using: .utf8), let prefs = (try? JSONDecoder().decode(JSONValue.self, from: data))?.object else { return [:] }
        var out: [String: String] = [:]
        for (name, value) in prefs["ccm"]?.object ?? [:] {
            if let text = value.string, !text.isEmpty { out[name] = text }
        }
        let texts = [
            "theme": "ccm.theme", "locale": "ccm.locale", "ui_font": "ccm.font.ui", "code_font": "ccm.font.code",
            "default_agent": "ccm.defaultAgent", ThemeStore.motionKey: ThemeStore.motionKey,
            "custom_theme": ThemeStore.customKey, ShortcutsBridge.storeKey: ShortcutsBridge.storeKey,
        ]
        for (field, name) in texts {
            if let text = prefs[field]?.string, !text.isEmpty { out[name] = text }
        }
        let flags = ["notifications": "ccm.notify", "clash_toast": "ccm.notify.clash", "queue_auto": "ccm.queueAuto", "code_wrap": "ccm.codeWrap"]
        for (field, name) in flags {
            if case .bool(let on) = prefs[field] { out[name] = on ? "1" : "0" }
        }
        for (field, name) in ["term_font": "ccm.termFontSize", "context_warn": "ccm.contextWarn"] {
            if case .number(let n) = prefs[field], let whole = Int(exactly: n) { out[name] = String(whole) }
        }
        return out
    }
}
