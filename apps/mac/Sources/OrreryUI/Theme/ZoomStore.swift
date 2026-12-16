import Foundation

public protocol ZoomStore: Sendable {
    func load() -> Double
    func save(_ level: Double)
}

public enum ZoomMigration {
    public static func resolve(store: any ZoomStore, defaults: UserDefaults, key: String = UIZoom.prefKey) -> Double {
        let shared = UIZoom.clamp(store.load())
        guard defaults.object(forKey: key) != nil else { return shared }
        let old = UIZoom.clamp(defaults.double(forKey: key))
        defaults.removeObject(forKey: key)
        guard shared == 0, old != 0 else { return shared }
        store.save(old)
        return old
    }
}
