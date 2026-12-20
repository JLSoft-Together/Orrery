import Foundation
@preconcurrency import OrreryFFI

public struct McpProbeItem: Sendable, Equatable {
    public var tabId: String
    public var ptyId: String
    public var preset: String

    public init(tabId: String, ptyId: String, preset: String) {
        self.tabId = tabId
        self.ptyId = ptyId
        self.preset = preset
    }
}

extension FfiPaneWake {
    public func mcpMissing(_ items: [McpProbeItem]) async -> Set<String> {
        guard !items.isEmpty, let host = await slot.current() else { return [] }
        return await Task.detached(priority: .utility) {
            Set(items.filter { mcpPaneMissing(core: host.handle, ptyId: $0.ptyId, preset: $0.preset) }.map(\.tabId))
        }.value
    }
}
