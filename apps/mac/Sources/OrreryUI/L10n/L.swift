import Foundation

public enum AppLanguage: String, Sendable, CaseIterable, Identifiable {
    case system, en, vi

    public var id: String { rawValue }
    public var labelKey: String { "lang.\(rawValue)" }
}

public enum L {
    private static let box = LanguageBox()

    public static var language: AppLanguage {
        get { box.get().0 }
        set { box.set(newValue); HostL10n.invalidate() }
    }

    public static func s(_ key: String) -> String {
        box.get().1.localizedString(forKey: key, value: nil, table: "Localizable")
    }

    public static func s(_ key: String, in language: AppLanguage) -> String {
        bundle(for: language).localizedString(forKey: key, value: nil, table: "Localizable")
    }

    public static func f(_ key: String, _ args: any CVarArg...) -> String {
        String(format: s(key), locale: locale, arguments: args)
    }

    public static func n(_ key: String, _ count: Int) -> String {
        f(count == 1 ? key + ".one" : key, count)
    }

    public static var locale: Locale {
        language == .system ? Locale.current : Locale(identifier: language.rawValue)
    }

    public static var bundle: Bundle { .module }

    private static let enBundle = load(.en)
    private static let viBundle = load(.vi)

    static func bundle(for language: AppLanguage) -> Bundle {
        switch language {
        case .system: .module
        case .en: enBundle
        case .vi: viBundle
        }
    }

    private static func load(_ language: AppLanguage) -> Bundle {
        guard let path = Bundle.module.path(forResource: language.rawValue, ofType: "lproj"), let b = Bundle(path: path) else { return .module }
        return b
    }
}

final class LanguageBox: @unchecked Sendable {
    private let lock = NSLock()
    private var language = AppLanguage.system
    private var bundle = Bundle.module

    func get() -> (AppLanguage, Bundle) {
        lock.lock()
        defer { lock.unlock() }
        return (language, bundle)
    }

    func set(_ next: AppLanguage) {
        let b = L.bundle(for: next)
        lock.lock()
        language = next
        bundle = b
        lock.unlock()
    }
}
