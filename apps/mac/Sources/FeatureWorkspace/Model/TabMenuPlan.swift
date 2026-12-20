import Foundation

public enum TabMenuAction: Equatable, Sendable {
    case open, rename, resetName
    case move(group: String)
    case moveNone
    case zoom, unzoom, dim, undim
    case close, closeOthers
}

public struct TabMenuItem: Equatable, Sendable {
    public var action: TabMenuAction
    public var separatorBefore: Bool
    public var disabled: Bool
}

public struct TabMenuContext: Equatable, Sendable {
    public var active: Bool
    public var siblings: Int
    public var otherGroups: [String]
    public var canZoom: Bool
    public var zoomed: Bool
    public var dimOn: Bool
    public var renamed: Bool

    public init(active: Bool, siblings: Int, otherGroups: [String], canZoom: Bool, zoomed: Bool, dimOn: Bool, renamed: Bool = false) {
        self.renamed = renamed
        self.active = active
        self.siblings = siblings
        self.otherGroups = otherGroups
        self.canZoom = canZoom
        self.zoomed = zoomed
        self.dimOn = dimOn
    }
}

public enum TabMenuPlan {
    public static let maxMoveTargets = 5

    public static func make(_ c: TabMenuContext) -> [TabMenuItem] {
        var out: [TabMenuItem] = []
        func add(_ a: TabMenuAction, sep: Bool = false, disabled: Bool = false) {
            out.append(TabMenuItem(action: a, separatorBefore: sep, disabled: disabled))
        }
        if !c.active { add(.open) }
        add(.rename)
        if c.renamed { add(.resetName) }
        if c.otherGroups.isEmpty {
            add(.moveNone, disabled: true)
        } else {
            for g in c.otherGroups.prefix(maxMoveTargets) { add(.move(group: g)) }
        }
        if c.canZoom {
            add(c.zoomed ? .unzoom : .zoom, sep: true)
            add(c.dimOn ? .undim : .dim)
        }
        add(.close, sep: true)
        if c.siblings > 0 { add(.closeOthers) }
        return out
    }
}

extension WorkspaceModel {
    public func tabMenuContext(tabId: String) -> TabMenuContext? {
        guard let group = layout.group(of: tabId) else { return nil }
        let others = layout.groups.filter { $0.id != group.id }.map(\.id)
        return TabMenuContext(
            active: group.activeId == tabId && layout.focusedGroup?.id == group.id,
            siblings: group.tabs.count - 1, otherGroups: others, canZoom: canZoom,
            zoomed: zoomedGroupId == group.id, dimOn: dimInactive,
            renamed: group.tabs.first { $0.id == tabId }?.renamed ?? false
        )
    }
}
