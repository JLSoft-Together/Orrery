import Foundation
@preconcurrency import OrreryFFI

public struct CoreHeader: Sendable, Equatable {
    public var needs = 0
    public var running = 0
    public var idle = 0
    public var ended = 0
    public var worstProvider: String?
    public var worstLeft: Int?
    public var worstStale = false

    public init() {}

    init(_ dto: HeaderDto) {
        needs = Int(dto.needs)
        running = Int(dto.running)
        idle = Int(dto.idle)
        ended = Int(dto.ended)
        worstProvider = dto.worst?.provider
        worstLeft = dto.worst.map { Int($0.left) }
        worstStale = dto.worstStale
    }
}

public struct CoreRailHead: Sendable, Equatable, Identifiable {
    public let key: String
    public let name: String
    public let root: String?
    public let live: Bool
    public let active: Bool
    public let needs: Int
    public let failed: Int
    public let tabKeys: [String]
    public var id: String { key }

    init(_ dto: RailHeadDto) {
        key = dto.key
        name = dto.name
        root = dto.root
        live = dto.live
        active = dto.active
        needs = Int(dto.needs)
        failed = Int(dto.failed)
        tabKeys = dto.tabKeys
    }
}

public struct CoreRailItem: Sendable, Equatable, Identifiable {
    public let key: String
    public let kind: String
    public let paneKey: String?
    public let tabKey: String?
    public let agent: String?
    public let task: String?
    public let state: String?
    public let count: Int
    public let focused: Bool
    public var id: String { key }

    init(_ dto: RailItemDto) {
        key = dto.key
        kind = dto.kind
        if let r = dto.row {
            paneKey = r.paneKey
            tabKey = r.tabKey
            agent = r.agent
            task = r.task
            state = r.state
            count = 1
            focused = r.focused
        } else if let g = dto.group {
            paneKey = g.paneKeys.first
            tabKey = g.tabKey
            agent = nil
            task = g.title
            state = g.state
            count = Int(g.count)
            focused = g.focused
        } else {
            paneKey = nil
            tabKey = nil
            agent = nil
            task = nil
            state = nil
            count = 0
            focused = false
        }
    }
}

public struct CoreInboxItem: Sendable, Equatable, Identifiable {
    public let id: String
    public let reason: String
    public let group: String
    public let terminalId: String?
    public let paneKey: String?
    public let since: String?
    public let stamp: String
    public let question: String?
    public let file: String?
    public let peer: String?
    public let note: String?

    public init(id: String, reason: String, group: String, terminalId: String?, paneKey: String?, since: String?, stamp: String, question: String?, file: String?, peer: String?, note: String?) {
        self.id = id
        self.reason = reason
        self.group = group
        self.terminalId = terminalId
        self.paneKey = paneKey
        self.since = since
        self.stamp = stamp
        self.question = question
        self.file = file
        self.peer = peer
        self.note = note
    }

    init(_ dto: InboxItemDto) {
        self.init(
            id: dto.id, reason: dto.reason, group: dto.group, terminalId: dto.terminalId, paneKey: dto.paneKey, since: dto.since,
            stamp: dto.stamp, question: dto.question, file: dto.file, peer: dto.peer, note: dto.note?.text
        )
    }
}

public struct CoreUsage: Sendable, Equatable {
    public let startDay: String
    public let selectedDay: String?
    public let heroTotal: Double
    public let dailyAverage: Double?
    public let todayCost: Double
    public let todayVolume: UInt64

    init(_ dto: UsageViewDto) {
        startDay = dto.startDay
        selectedDay = dto.selectedDay
        heroTotal = dto.heroTotal
        dailyAverage = dto.dailyAverage
        todayCost = dto.todayCost
        todayVolume = dto.todayVolume
    }
}

public struct CoreDerived: Sendable, Equatable {
    public private(set) var rev: UInt64 = 0
    public private(set) var stale = false
    public private(set) var urgent = false
    public private(set) var header: CoreHeader?
    public private(set) var railHeads: [CoreRailHead] = []
    public private(set) var railOrder: [String] = []
    public private(set) var railItems: [String: CoreRailItem] = [:]
    public private(set) var inbox: [CoreInboxItem] = []
    public private(set) var usage: CoreUsage?
    public private(set) var terminalOrder: [String] = []
    public private(set) var terminals: [String: TerminalSession] = [:]

    public init() {}

    public var orderedTerminals: [TerminalSession] { terminalOrder.compactMap { terminals[$0] } }

    mutating func store(terminals json: [String]) {
        for text in json {
            guard let t = JSONValue.parse(text)?.decode(TerminalSession.self), terminalOrder.contains(t.id) else { continue }
            terminals[t.id] = t
        }
    }

    public var railRows: [CoreRailItem] { railOrder.compactMap { railItems[$0] } }

    public func inboxItem(forTerminal id: String) -> CoreInboxItem? {
        inbox.first { $0.terminalId == id }
    }

    @discardableResult
    mutating func apply(_ f: FrameDto) -> [String] {
        if f.full {
            railItems = [:]
            railOrder = []
            terminalOrder = []
        }
        rev = f.rev
        stale = f.stale
        urgent = f.urgent
        if let h = f.header { header = CoreHeader(h) }
        if let r = f.rail {
            if let heads = r.heads { railHeads = heads.map(CoreRailHead.init) }
            for k in r.delta.removed { railItems[k] = nil }
            for i in r.delta.upserted { railItems[i.key] = CoreRailItem(i) }
            if let order = r.delta.order { railOrder = order }
            else {
                railOrder.removeAll { railItems[$0] == nil }
                let known = Set(railOrder)
                for i in r.delta.upserted where !known.contains(i.key) { railOrder.append(i.key) }
            }
        }
        if let i = f.inbox { inbox = i.map(CoreInboxItem.init) }
        if let u = f.usage { usage = CoreUsage(u) }
        let gone = Set(f.terminalsRemoved)
        if !gone.isEmpty { terminalOrder.removeAll { gone.contains($0) } }
        for id in f.terminals where !terminalOrder.contains(id) { terminalOrder.append(id) }
        if let order = f.terminalOrder { terminalOrder = order }
        let live = Set(terminalOrder)
        for id in terminals.keys where !live.contains(id) { terminals[id] = nil }
        return f.terminals
    }
}
