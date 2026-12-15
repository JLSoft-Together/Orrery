import Foundation
@preconcurrency import OrreryFFI

public struct CoreTreeNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var kind: String
    public var depth: Int
    public var label: String
    public var expandable: Bool
    public var folded: Bool
    public var live: Bool
    public var active: Bool
    public var sessions: Int
    public var needs: Int
    public var failed: Int
    public var state: String?
    public var dot: String?
    public var tone: Int?
    public var agent: String?
    public var model: String?
    public var age: String?
    public var branch: String?
    public var path: String?
    public var paneKey: String?
    public var tabKey: String?
    public var focused: Bool

    init(_ n: TreeNodeDto) {
        id = n.id
        kind = n.kind
        depth = Int(n.depth)
        label = n.label
        expandable = n.expandable
        folded = n.folded
        live = n.live
        active = n.active
        sessions = Int(n.sessions)
        needs = Int(n.needs)
        failed = Int(n.failed)
        state = n.state
        dot = n.dot
        tone = n.tone.map(Int.init)
        agent = n.agent
        model = n.model
        age = n.age
        branch = n.branch
        path = n.path
        paneKey = n.paneKey
        tabKey = n.tabKey
        focused = n.focused
    }
}

public struct CoreAppPage: Sendable, Equatable, Identifiable {
    public var id: String
    public var badge: Int?

    init(_ p: AppPageDto) {
        id = p.id
        badge = p.badge.map(Int.init)
    }
}

public struct CoreRailTree: Sendable, Equatable {
    public var pages: [CoreAppPage]
    public var nodes: [CoreTreeNode]
    public var sessions: Int
    public var needs: Int

    init(_ t: RailTreeDto) {
        pages = t.pages.map(CoreAppPage.init)
        nodes = t.nodes.map(CoreTreeNode.init)
        sessions = Int(t.sessions)
        needs = Int(t.needs)
    }
}

public struct CoreQuotaWindow: Sendable, Equatable {
    public var key: String
    public var used: Double
    public var tone: String
    public var resetsAt: Double?
    public var fullAt: Double?

    init(_ w: QuotaWindowDto) {
        key = w.key
        used = w.used
        tone = w.tone
        resetsAt = w.resetsAt
        fullAt = w.fullAt
    }
}

public struct CoreStatusCell: Sendable, Equatable, Identifiable {
    public var id: String
    public var stale: Bool
    public var tone: String?
    public var text: String?
    public var count: Int?
    public var name: String?
    public var windows: [CoreQuotaWindow]
    public var ready: Bool?

    init(_ c: StatusCellDto) {
        id = c.id
        stale = c.stale
        tone = c.tone
        text = c.text
        count = c.count.map(Int.init)
        name = c.name
        windows = c.windows.map(CoreQuotaWindow.init)
        ready = c.ready
    }
}
