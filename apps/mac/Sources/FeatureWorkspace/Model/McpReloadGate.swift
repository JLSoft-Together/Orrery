import Foundation
import OrreryBridge

public enum McpReloadGate: Sendable, Equatable {
    case ready, busy, notOwned

    public static func gate(status: SessionStatus?, owned: Bool) -> McpReloadGate {
        guard owned else { return .notOwned }
        switch status {
        case .idle, .done, .stale, .error: return .ready
        default: return .busy
        }
    }

    public var helpKey: String? {
        switch self {
        case .ready: nil
        case .busy: "ws.mcp.reload.help.busy"
        case .notOwned: "ws.mcp.reload.help.attached"
        }
    }
}
