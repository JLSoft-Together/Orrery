import Foundation
import OrreryFFI

public enum HostText {
    public static func t(locale: String, key: String, args: [String: Any] = [:]) -> String {
        i18nT(locale: locale, key: key, argsJson: json(args))
    }

    static func json(_ args: [String: Any]) -> String {
        guard !args.isEmpty, JSONSerialization.isValidJSONObject(args), let data = try? JSONSerialization.data(withJSONObject: args, options: [.sortedKeys]) else { return "{}" }
        return String(decoding: data, as: UTF8.self)
    }
}
