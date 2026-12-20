import Foundation

public enum PaneHeadSlot: String, Sendable, CaseIterable {
    case status, clash, changes, queue, focus, zoom, mode
    case openFiles, openChanges, openLog, menu
}

public struct PaneHeadPlan: Sendable, Equatable {
    public var pinned: [PaneHeadSlot]
    public var hover: [PaneHeadSlot]

    public var all: [PaneHeadSlot] { pinned + hover }

    public static func make(tab: PaneTab, info: PaneHeaderInfo, focusMode: Bool, zoomHidden: Int, queueCount: Int) -> PaneHeadPlan {
        var pinned: [PaneHeadSlot] = []
        var hover: [PaneHeadSlot] = []
        let agent = tab.session != nil || tab.source == .shell
        if info.status != nil { pinned.append(.status) }
        if !info.clash.isEmpty { pinned.append(.clash) }
        if let n = info.changes, n > 0 { pinned.append(.changes) }
        if agent, queueCount > 0 { pinned.append(.queue) }
        if focusMode { pinned.append(.focus) }
        if zoomHidden > 0 { pinned.append(.zoom) }
        if tab.sessionId != nil { pinned.append(.mode) }
        if agent, queueCount == 0 { hover.append(.queue) }
        if agent, tab.cwd != nil { hover += [.openFiles, .openChanges, .openLog] }
        hover.append(.menu)
        return PaneHeadPlan(pinned: pinned, hover: hover)
    }

    public static func showsHover(focused: Bool, hovering: Bool) -> Bool { focused || hovering }
}
