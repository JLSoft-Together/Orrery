@preconcurrency import OrreryFFI
import Observation

@MainActor
@Observable
public final class TerminalRowModel {
    public let id: String
    public private(set) var title: String
    public private(set) var project: String
    public private(set) var status: RowStatus
    public private(set) var agentCount: UInt32
    public private(set) var activity: String
    public private(set) var updatedMs: UInt64
    public private(set) var unread: UInt32
    public private(set) var waiting: Bool
    public private(set) var cpuPct: Float

    init(_ d: TerminalRowDto) {
        id = d.id
        title = d.title
        project = d.project
        status = d.status
        agentCount = d.agentCount
        activity = d.activity
        updatedMs = d.updatedMs
        unread = d.unread
        waiting = d.waiting
        cpuPct = d.cpuPct
    }

    func apply(_ d: TerminalRowDto) {
        if title != d.title { title = d.title }
        if project != d.project { project = d.project }
        if status != d.status { status = d.status }
        if agentCount != d.agentCount { agentCount = d.agentCount }
        if activity != d.activity { activity = d.activity }
        if updatedMs != d.updatedMs { updatedMs = d.updatedMs }
        if unread != d.unread { unread = d.unread }
        if waiting != d.waiting { waiting = d.waiting }
        if cpuPct != d.cpuPct { cpuPct = d.cpuPct }
    }
}

@MainActor
@Observable
public final class AgentRowModel {
    public let id: String
    public private(set) var terminalId: String
    public private(set) var name: String
    public private(set) var status: RowStatus
    public private(set) var tool: String
    public private(set) var updatedMs: UInt64

    init(_ d: AgentRowDto) {
        id = d.id
        terminalId = d.terminalId
        name = d.name
        status = d.status
        tool = d.tool
        updatedMs = d.updatedMs
    }

    func apply(_ d: AgentRowDto) {
        if terminalId != d.terminalId { terminalId = d.terminalId }
        if name != d.name { name = d.name }
        if status != d.status { status = d.status }
        if tool != d.tool { tool = d.tool }
        if updatedMs != d.updatedMs { updatedMs = d.updatedMs }
    }
}

@MainActor
@Observable
public final class MonitorStore {
    public private(set) var order: [String] = []
    public private(set) var header = HeaderDto(total: 0, running: 0, waiting: 0, agents: 0)
    @ObservationIgnored private var rows: [String: TerminalRowModel] = [:]
    @ObservationIgnored private var agents: [String: AgentRowModel] = [:]
    @ObservationIgnored public private(set) var rev: UInt64 = 0
    @ObservationIgnored public private(set) var gaps = 0
    @ObservationIgnored public var onGap: (() -> Void)?

    public init() {}

    public var rowCount: Int { rows.count }
    public var agentCount: Int { agents.count }

    public func row(_ id: String) -> TerminalRowModel? { rows[id] }
    public func agent(_ id: String) -> AgentRowModel? { agents[id] }

    @discardableResult
    public func apply(_ frame: FrameDto) -> Bool {
        guard frame.full || frame.baseRev == rev else {
            gaps += 1
            onGap?()
            return false
        }
        rev = frame.rev
        if frame.full {
            rows.removeAll(keepingCapacity: true)
            agents.removeAll(keepingCapacity: true)
        }
        for id in frame.changes.removed { rows[id] = nil }
        for id in frame.changes.agentsRemoved { agents[id] = nil }
        for dto in frame.changes.upserted {
            if let row = rows[dto.id] { row.apply(dto) } else { rows[dto.id] = TerminalRowModel(dto) }
        }
        for dto in frame.changes.agentsUpserted {
            if let a = agents[dto.id] { a.apply(dto) } else { agents[dto.id] = AgentRowModel(dto) }
        }
        if frame.full || frame.orderChanged, let next = frame.terminalOrder { order = next }
        if let h = frame.header, h != header { header = h }
        return true
    }
}
