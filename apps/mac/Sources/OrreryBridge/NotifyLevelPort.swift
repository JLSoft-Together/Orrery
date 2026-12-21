import Foundation
@preconcurrency import OrreryFFI

public protocol NotifyLevelPort: Sendable {
    func load() async -> String?
    func save(_ raw: String) async -> Bool
}

public struct FfiNotifyLevelPort: NotifyLevelPort {
    let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public func load() async -> String? {
        guard let host = await slot.wait() else { return nil }
        return await Task.detached(priority: .utility) {
            notifyLevelsLoad(core: host.handle)
        }.value
    }

    public func save(_ raw: String) async -> Bool {
        guard let host = await slot.current() else { return false }
        return await Task.detached(priority: .utility) {
            notifyLevelsSave(core: host.handle, raw: raw)
        }.value
    }
}
