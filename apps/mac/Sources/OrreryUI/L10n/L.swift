import Foundation

public enum L {
    public static func s(_ key: String) -> String {
        Bundle.module.localizedString(forKey: key, value: nil, table: "Localizable")
    }

    public static func f(_ key: String, _ args: any CVarArg...) -> String {
        String(format: s(key), locale: Locale.current, arguments: args)
    }

    public static var bundle: Bundle { .module }
}
