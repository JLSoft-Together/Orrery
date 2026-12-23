import E2EBridge
import Foundation
import OrreryBridge
import OrreryUI
import Router

#if ORRERY_E2E
@MainActor
enum E2EPrefs {
    static let keys = ["theme", "locale"]

    static func get(_ key: String, app: AppModel?) throws(E2EFailure) -> JSONValue {
        guard let app else { throw .notFound("app not ready") }
        switch key {
        case "theme": return .string(app.theme.id.rawValue)
        case "locale": return .string(app.settings.language.rawValue)
        default: throw .badArgs("unknown pref \(key), known: \(keys.joined(separator: ", "))")
        }
    }

    static func set(_ key: String, value: JSONValue, app: AppModel?) throws(E2EFailure) -> JSONValue {
        guard let app else { throw .notFound("app not ready") }
        guard let text = value.string else { throw .badArgs("pref \(key) needs a string") }
        switch key {
        case "theme":
            guard let id = ThemeId(resolving: text) else { throw .badArgs("unknown theme \(text)") }
            app.theme.followSystem = false
            app.theme.id = id
        case "locale":
            guard let language = AppLanguage(rawValue: text) else { throw .badArgs("unknown locale \(text)") }
            app.settings.language = language
        default: throw .badArgs("unknown pref \(key), known: \(keys.joined(separator: ", "))")
        }
        return try get(key, app: app)
    }
}
#endif
