import Foundation
import OrreryBridge

public enum PaneHeadSlot: String, Sendable, CaseIterable {
    case status, limit, clash, changes, queue, focus, zoom, mode, mcp, adopt
    case openFiles, openChanges, openLog, menu
}

public enum PaneHeadMore: String, Sendable, Equatable {
    case mode, queue, reloadMcp
}

public struct PaneHeadPlan: Sendable, Equatable {
    public var pinned: [PaneHeadSlot]
    public var hover: [PaneHeadSlot]
    public var more: [PaneHeadMore] = []

    public var all: [PaneHeadSlot] { pinned + hover }

    public static func make(tab: PaneTab, info: PaneHeaderInfo, focusMode: Bool, zoomHidden: Int, queueCount: Int, width: Double? = nil) -> PaneHeadPlan {
        var pinned: [PaneHeadSlot] = []
        var hover: [PaneHeadSlot] = []
        let agent = tab.session != nil || tab.source == .shell
        let actions = HeadActions.plan(agent: tab.sessionId != nil, chat: tab.sessionId != nil, width: width)
        if info.status != nil { pinned.append(.status) }
        if info.external { pinned.append(.adopt) }
        if info.limitResetsAt != nil { pinned.append(.limit) }
        if !info.clash.isEmpty { pinned.append(.clash) }
        if info.mcpMissing { pinned.append(.mcp) }
        if let n = info.changes, n > 0 { pinned.append(.changes) }
        if agent, queueCount > 0 { pinned.append(.queue) }
        if focusMode { pinned.append(.focus) }
        if zoomHidden > 0 { pinned.append(.zoom) }
        if actions.pinned.contains(.chat) { pinned.append(.mode) }
        if agent, queueCount == 0 { hover.append(.queue) }
        if agent, tab.cwd != nil { hover += [.openFiles, .openChanges, .openLog] }
        hover.append(.menu)
        return PaneHeadPlan(pinned: pinned, hover: hover, more: more(actions) + (info.mcpMissing ? [.reloadMcp] : []))
    }

    static func more(_ a: HeadActions) -> [PaneHeadMore] {
        a.menu.compactMap { k in
            switch k {
            case .chat: .mode
            case .prompts: .queue
            default: nil
            }
        }
    }

    public static func showsHover(focused: Bool, hovering: Bool) -> Bool { focused || hovering }
}
