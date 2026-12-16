import Foundation
@preconcurrency import OrreryFFI

public struct FfiPaneWake: Sendable {
    private let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    @discardableResult
    public func wake(paneKeys: [String]) async -> [String] {
        guard !paneKeys.isEmpty, let host = await slot.current() else { return [] }
        return await Task.detached(priority: .userInitiated) {
            wsWake(core: host.handle, keys: paneKeys)
        }.value
    }

    public func save(panesJson: String) async -> Bool {
        guard let host = await slot.current() else { return false }
        return await Task.detached(priority: .utility) {
            wsSavePanes(core: host.handle, json: panesJson)
        }.value
    }
}
