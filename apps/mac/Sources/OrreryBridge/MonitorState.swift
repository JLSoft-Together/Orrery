import Foundation

public struct MonitorState: Sendable, Equatable {
    public static let activityCap = 400

    public private(set) var terminals: [String: TerminalSession] = [:]
    public private(set) var terminalOrder: [String] = []
    public private(set) var agents: [String: Agent] = [:]
    public private(set) var activity: [ActivityEvent] = []
    public private(set) var limits: PlanLimits?
    public private(set) var codexLimits: PlanLimits?
    public private(set) var spans = SpanLog()
    public private(set) var usage: UsageSnapshot?
    public private(set) var favorites: [Favorite] = []
    public private(set) var snoozes: [String: SnoozeEntry] = [:]
    public private(set) var portConflicts: [PortConflict] = []
    public private(set) var history = HistoryFeed()
    public private(set) var notify: JSONValue?
    public private(set) var lastSeq: Int?
    private var rawTerminals: [String: JSONValue] = [:]
    private var rawAgents: [String: JSONValue] = [:]

    public enum Outcome: Sendable, Equatable { case applied, gap, stale }

    public init() {}

    public init(snapshot: MonitorSnapshot) {
        reset(snapshot, raw: nil)
    }

    public var orderedTerminals: [TerminalSession] { terminalOrder.compactMap { terminals[$0] } }

    public func agents(of terminalId: String) -> [Agent] {
        agents.values.filter { $0.terminalId == terminalId }.sorted { ($0.startedAt ?? "", $0.id) < ($1.startedAt ?? "", $1.id) }
    }

    public func activity(of terminalId: String) -> [ActivityEvent] {
        activity.filter { $0.terminalId == terminalId }
    }

    @discardableResult
    public mutating func apply(_ message: ServerMessage) -> Outcome {
        let startsWithSnapshot: Bool = {
            if case .snapshot = message.events.first { return true }
            return false
        }()
        if !message.direct, !startsWithSnapshot, let seq = message.seq, let last = lastSeq {
            if seq <= last { return .stale }
            if seq != last + 1 { return .gap }
        }
        for event in message.events { apply(event) }
        if !message.direct, let seq = message.seq { lastSeq = seq }
        return .applied
    }

    public mutating func apply(_ event: MonitorEvent) {
        switch event {
        case .snapshot(let snap, let raw): reset(snap, raw: raw)
        case .terminalCreated(let v): upsertTerminal(v, patch: false)
        case .terminalUpdated(let v): upsertTerminal(v, patch: true)
        case .terminalRemoved(let id):
            terminals[id] = nil
            rawTerminals[id] = nil
            terminalOrder.removeAll { $0 == id }
            spans.drop(id)
        case .agentCreated(let v): upsertAgent(v, patch: false)
        case .agentUpdated(let v): upsertAgent(v, patch: true)
        case .agentRemoved(let id):
            agents[id] = nil
            rawAgents[id] = nil
        case .activity(let a):
            activity.append(a)
            if activity.count > Self.activityCap { activity.removeFirst(activity.count - Self.activityCap) }
        case .limits(let l): limits = l
        case .codexLimits(let l): codexLimits = l
        case .toolSpan(let s): spans.upsert(s)
        case .toolSpans(let d): spans.replace(d)
        case .usageReset(let u): usage = u
        case .usageUpdated(let b):
            var u = usage ?? UsageSnapshot(buckets: [])
            u.merge(b)
            usage = u
        case .usageScan(let s):
            var u = usage ?? UsageSnapshot(buckets: [])
            u.scan = s
            usage = u
        case .usageRoots(let r):
            var u = usage ?? UsageSnapshot(buckets: [])
            u.roots = r
            usage = u
        case .favorites(let f): favorites = f
        case .snoozes(let m): snoozes = m
        case .portConflicts(let c): portConflicts = c
        case .history(let h): history.apply(h)
        case .ignored: break
        }
    }

    public mutating func apply(_ e: CoreEntities) {
        if e.full {
            terminals = [:]
            rawTerminals = [:]
            terminalOrder = []
            agents = [:]
            rawAgents = [:]
            activity = []
            lastSeq = nil
            spans.replace(ToolSpansData(spans: e.spans.flatMap(\.spans)))
        }
        for id in e.terminalsRemoved {
            terminals[id] = nil
            rawTerminals[id] = nil
            spans.drop(id)
        }
        for v in e.terminals { upsertTerminal(v, patch: false) }
        let live = Set(terminals.keys)
        terminalOrder.removeAll { !live.contains($0) }
        if let order = e.terminalOrder {
            let known = order.filter { live.contains($0) }
            let seen = Set(known)
            terminalOrder = known + terminalOrder.filter { !seen.contains($0) }
        }
        for id in e.agentsRemoved {
            agents[id] = nil
            rawAgents[id] = nil
        }
        for v in e.agents { upsertAgent(v, patch: false) }
        if !e.activity.isEmpty {
            activity.append(contentsOf: e.activity)
            if activity.count > Self.activityCap { activity.removeFirst(activity.count - Self.activityCap) }
        }
        if !e.full {
            for id in e.spansRemoved { spans.drop(id) }
            for d in e.spans { spans.replace(d) }
        }
        if let l = e.limits { limits = l }
        if let l = e.codexLimits { codexLimits = l }
        if let u = e.usage { usage = u }
        if let f = e.favorites { favorites = f }
        if let s = e.snoozes { snoozes = s }
        if let c = e.portConflicts { portConflicts = c }
        for h in e.history { history.apply(h) }
        if let n = e.notify { notify = n }
    }

    private mutating func reset(_ snap: MonitorSnapshot, raw: JSONValue?) {
        terminals = Dictionary(snap.terminals.map { ($0.id, $0) }, uniquingKeysWith: { _, b in b })
        terminalOrder = snap.terminals.map(\.id)
        agents = Dictionary(snap.agents.map { ($0.id, $0) }, uniquingKeysWith: { _, b in b })
        activity = Array(snap.activity.suffix(Self.activityCap))
        limits = snap.limits
        codexLimits = snap.codexLimits
        usage = snap.usage
        favorites = snap.favorites ?? []
        snoozes = snap.snoozes ?? [:]
        portConflicts = snap.portConflicts ?? []
        rawTerminals = [:]
        rawAgents = [:]
        if case .array(let list)? = raw?["terminals"] {
            for v in list { if let id = v["id"]?.string { rawTerminals[id] = v } }
        }
        if case .array(let list)? = raw?["agents"] {
            for v in list { if let id = v["id"]?.string { rawAgents[id] = v } }
        }
        lastSeq = nil
    }

    private mutating func upsertTerminal(_ value: JSONValue, patch: Bool) {
        guard let id = value["id"]?.string else { return }
        let merged = merge(rawTerminals[id] ?? encoded(terminals[id]), value, patch: patch)
        guard let t = merged.decode(TerminalSession.self) else { return }
        rawTerminals[id] = merged
        if terminals[id] == nil { terminalOrder.append(id) }
        terminals[id] = t
    }

    private mutating func upsertAgent(_ value: JSONValue, patch: Bool) {
        guard let id = value["id"]?.string else { return }
        let merged = merge(rawAgents[id] ?? encoded(agents[id]), value, patch: patch)
        guard let a = merged.decode(Agent.self) else { return }
        rawAgents[id] = merged
        agents[id] = a
    }

    private func merge(_ base: JSONValue?, _ value: JSONValue, patch: Bool) -> JSONValue {
        guard patch, let base else { return value }
        return base.merging(patch: value)
    }

    private func encoded<T: Encodable>(_ v: T?) -> JSONValue? {
        guard let v, let data = try? JSONEncoder().encode(v) else { return nil }
        return try? JSONDecoder().decode(JSONValue.self, from: data)
    }
}
