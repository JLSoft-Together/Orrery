import Foundation
@preconcurrency import OrreryFFI

public struct CoreEntities: Sendable, Equatable {
    public var full = false
    public var stale = false
    public var terminals: [JSONValue] = []
    public var terminalsRemoved: [String] = []
    public var terminalOrder: [String]?
    public var agents: [JSONValue] = []
    public var agentsRemoved: [String] = []
    public var activity: [ActivityEvent] = []
    public var spans: [ToolSpansData] = []
    public var spansRemoved: [String] = []
    public var limits: PlanLimits??
    public var codexLimits: PlanLimits??
    public var usage: UsageSnapshot??
    public var favorites: [Favorite]?
    public var snoozes: [String: SnoozeEntry]?
    public var portConflicts: [PortConflict]?
    public var history: [HistoryEvent] = []
    public var notify: JSONValue?

    public init() {}

    public init?(frame: FrameDto) {
        let pushed = frame.notify.flatMap(JSONValue.parse)
        guard let e = frame.entities else {
            guard let pushed else { return nil }
            stale = frame.stale
            notify = pushed
            return
        }
        notify = pushed
        full = e.full || frame.full
        stale = frame.stale
        terminals = e.terminals.compactMap(JSONValue.parse)
        terminalsRemoved = frame.terminalsRemoved
        terminalOrder = frame.terminalOrder
        agents = e.agents.compactMap(JSONValue.parse)
        agentsRemoved = frame.agentsRemoved
        activity = e.activity.compactMap { JSONValue.parse($0)?.decode(ActivityEvent.self) }
        spans = e.spans.compactMap { JSONValue.parse($0)?.decode(ToolSpansData.self) }
        spansRemoved = e.spansRemoved
        limits = Self.optional(e.limits, PlanLimits.self)
        codexLimits = Self.optional(e.codexLimits, PlanLimits.self)
        usage = Self.optional(e.usage, UsageSnapshot.self)
        favorites = e.favorites.flatMap { JSONValue.parse($0)?.decode([Favorite].self) }
        snoozes = e.snoozes.flatMap { JSONValue.parse($0)?.decode([String: SnoozeEntry].self) }
        history = Self.historyEvents(e.history)
        portConflicts = e.resources.map { text in JSONValue.parse(text)?.decode(ResourceConflicts.self)?.conflicts ?? [] }
    }

    static func historyEvents(_ h: HistoryEntitiesDto?) -> [HistoryEvent] {
        guard let h else { return [] }
        var out: [HistoryEvent] = []
        if let sessions = h.sessions { out.append(.data(sessions)) }
        if let t = h.timeline { out.append(.timeline(t)) }
        if let t = h.heatmap { out.append(.heatmap(t)) }
        if let t = h.toolStats { out.append(.toolStats(t)) }
        if let t = h.promptSearch { out.append(.promptSearch(t)) }
        return out
    }

    static func optional<T: Decodable>(_ text: String?, _ type: T.Type) -> T?? {
        guard let text, let value = JSONValue.parse(text) else { return nil }
        if case .null = value { return .some(nil) }
        guard let decoded = value.decode(type) else { return nil }
        return .some(decoded)
    }

    public static func updates(_ e: CoreEntities, last: inout ConnectionState?) -> [SourceUpdate] {
        var out: [SourceUpdate] = []
        let want: ConnectionState = e.stale ? .connecting : .live
        if last != want {
            last = want
            out.append(.state(want))
        }
        if !e.isEmpty { out.append(.entities(e)) }
        return out
    }

    public var isEmpty: Bool {
        !full && terminals.isEmpty && terminalsRemoved.isEmpty && terminalOrder == nil && agents.isEmpty && agentsRemoved.isEmpty
            && activity.isEmpty && spans.isEmpty && spansRemoved.isEmpty && limits == nil && codexLimits == nil && usage == nil
            && favorites == nil && snoozes == nil && portConflicts == nil && history.isEmpty && notify == nil
    }
}
