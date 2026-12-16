import Foundation
@preconcurrency import OrreryFFI

protocol AppearanceBoundsApi: Sendable {
    func bounds(dataDir: String) -> PixelBounds?
    func setBounds(dataDir: String, _ bounds: PixelBounds)
}

protocol LiveBoundsApi: Sendable {
    func lookBounds() -> PixelBounds?
    func setLookBounds(_ bounds: PixelBounds)
}

extension PixelBounds {
    init(_ dto: BoundsDto) {
        self.init(x: Int(dto.x), y: Int(dto.y), width: Int(dto.width), height: Int(dto.height), maximized: dto.maximized)
    }

    var dto: BoundsDto {
        BoundsDto(
            x: Int32(clamping: x), y: Int32(clamping: y),
            width: UInt32(clamping: max(width, 0)), height: UInt32(clamping: max(height, 0)),
            maximized: maximized
        )
    }
}

struct FfiAppearanceBounds: AppearanceBoundsApi {
    func bounds(dataDir: String) -> PixelBounds? {
        appearanceBounds(dataDir: dataDir).map(PixelBounds.init)
    }

    func setBounds(dataDir: String, _ bounds: PixelBounds) {
        setAppearanceBounds(dataDir: dataDir, bounds: bounds.dto)
    }
}

struct FfiLiveBounds: LiveBoundsApi, @unchecked Sendable {
    let handle: CoreHandle

    func lookBounds() -> PixelBounds? {
        handle.lookBounds().map(PixelBounds.init)
    }

    func setLookBounds(_ bounds: PixelBounds) {
        handle.setLookBounds(bounds: bounds.dto)
    }
}

final class CoreBoundsPort: WindowBoundsPort, @unchecked Sendable {
    static let legacyKey = "ccm.mac.window.bounds.v1"

    private let dataDir: String?
    private let api: any AppearanceBoundsApi
    private let defaults: UserDefaults
    private let legacyKey: String
    private let live: @Sendable () -> (any LiveBoundsApi)?

    init(
        dataDir: String?,
        api: any AppearanceBoundsApi = FfiAppearanceBounds(),
        defaults: UserDefaults = .standard,
        legacyKey: String = CoreBoundsPort.legacyKey,
        live: @escaping @Sendable () -> (any LiveBoundsApi)? = { nil }
    ) {
        self.dataDir = dataDir.flatMap { $0.isEmpty ? nil : $0 }
        self.api = api
        self.defaults = defaults
        self.legacyKey = legacyKey
        self.live = live
    }

    func load() -> PixelBounds? {
        if let running = live(), let current = running.lookBounds() { return current }
        let old = legacy()
        guard let dataDir else { return old }
        if let stored = api.bounds(dataDir: dataDir) { return stored }
        guard let old else { return nil }
        api.setBounds(dataDir: dataDir, old)
        defaults.removeObject(forKey: legacyKey)
        return old
    }

    func save(_ bounds: PixelBounds) {
        if let running = live() {
            running.setLookBounds(bounds)
            return
        }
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
