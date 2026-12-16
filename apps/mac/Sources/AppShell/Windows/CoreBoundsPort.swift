import Foundation
@preconcurrency import OrreryFFI

protocol AppearanceBoundsApi: Sendable {
    func bounds(dataDir: String) -> PixelBounds?
    func setBounds(dataDir: String, _ bounds: PixelBounds)
}

struct FfiAppearanceBounds: AppearanceBoundsApi {
    func bounds(dataDir: String) -> PixelBounds? {
        appearanceBounds(dataDir: dataDir).map {
            PixelBounds(x: Int($0.x), y: Int($0.y), width: Int($0.width), height: Int($0.height), maximized: $0.maximized)
        }
    }

    func setBounds(dataDir: String, _ bounds: PixelBounds) {
        setAppearanceBounds(dataDir: dataDir, bounds: BoundsDto(
            x: Int32(clamping: bounds.x), y: Int32(clamping: bounds.y),
            width: UInt32(clamping: max(bounds.width, 0)), height: UInt32(clamping: max(bounds.height, 0)),
            maximized: bounds.maximized
        ))
    }
}

final class CoreBoundsPort: WindowBoundsPort, @unchecked Sendable {
    static let legacyKey = "ccm.mac.window.bounds.v1"

    private let dataDir: String?
    private let api: any AppearanceBoundsApi
    private let defaults: UserDefaults
    private let legacyKey: String

    init(dataDir: String?, api: any AppearanceBoundsApi = FfiAppearanceBounds(), defaults: UserDefaults = .standard, legacyKey: String = CoreBoundsPort.legacyKey) {
        self.dataDir = dataDir.flatMap { $0.isEmpty ? nil : $0 }
        self.api = api
        self.defaults = defaults
        self.legacyKey = legacyKey
    }

    func load() -> PixelBounds? {
        let old = legacy()
        guard let dataDir else { return old }
        if let stored = api.bounds(dataDir: dataDir) { return stored }
        guard let old else { return nil }
        api.setBounds(dataDir: dataDir, old)
        defaults.removeObject(forKey: legacyKey)
        return old
    }

    func save(_ bounds: PixelBounds) {
        guard let dataDir else {
            if let data = try? JSONEncoder().encode(bounds) { defaults.set(data, forKey: legacyKey) }
            return
        }
        api.setBounds(dataDir: dataDir, bounds)
    }

    private func legacy() -> PixelBounds? {
        defaults.data(forKey: legacyKey).flatMap { try? JSONDecoder().decode(PixelBounds.self, from: $0) }
    }
}
