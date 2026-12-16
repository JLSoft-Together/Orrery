import Foundation
import OrreryBridge

public enum HostL10n {
    public typealias Resolver = @Sendable (_ locale: String, _ key: String, _ args: [String: Any]) -> String

    private static let state = HostL10nState()

    public static var resolver: Resolver {
        get { state.resolver }
        set { state.setResolver(newValue) }
    }

    public static var localeCode: String {
        let language = L.language
        if language != .system { return language.rawValue }
        let preferred = Locale.preferredLanguages.first ?? "en"
        return preferred.hasPrefix("vi") ? "vi" : "en"
    }

    public static func t(_ key: String, _ args: [String: Any] = [:]) -> String {
        state.text(locale: localeCode, key: key, args: args)
    }

    public static func invalidate() {
        state.clear()
    }

    public static func setLanguage(_ language: AppLanguage) {
        L.language = language
        invalidate()
    }
}

final class HostL10nState: @unchecked Sendable {
    private let lock = NSLock()
    private var cache: [String: String] = [:]
    private var custom: HostL10n.Resolver = { locale, key, args in HostText.t(locale: locale, key: key, args: args) }

    var resolver: HostL10n.Resolver {
        lock.lock()
        defer { lock.unlock() }
        return custom
    }

    func setResolver(_ next: @escaping HostL10n.Resolver) {
        lock.lock()
        custom = next
        cache.removeAll()
        lock.unlock()
    }

    func clear() {
        lock.lock()
        cache.removeAll()
        lock.unlock()
    }

    func text(locale: String, key: String, args: [String: Any]) -> String {
        let id = Self.cacheKey(locale, key, args)
        lock.lock()
        if let hit = cache[id] {
            lock.unlock()
            return hit
        }
        let resolve = custom
        lock.unlock()
        let value = resolve(locale, key, args)
        lock.lock()
        cache[id] = value
        lock.unlock()
        return value
    }

    static func cacheKey(_ locale: String, _ key: String, _ args: [String: Any]) -> String {
        guard !args.isEmpty else { return "\(locale)|\(key)" }
        let tail = args.keys.sorted().map { "\($0)=\(args[$0] ?? "")" }.joined(separator: "&")
        return "\(locale)|\(key)|\(tail)"
    }
}
