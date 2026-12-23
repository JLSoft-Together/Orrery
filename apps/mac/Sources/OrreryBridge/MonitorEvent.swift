import Foundation

public enum MonitorEvent: Sendable, Equatable {
    case snapshot(MonitorSnapshot, raw: JSONValue)
    case terminalCreated(JSONValue)
    case terminalUpdated(JSONValue)
    case terminalRemoved(String)
    case agentCreated(JSONValue)
    case agentUpdated(JSONValue)
    case agentRemoved(String)
    case activity(ActivityEvent)
    case limits(PlanLimits)
    case codexLimits(PlanLimits)
    case toolSpan(ToolSpan)
    case toolSpans(ToolSpansData)
    case usageReset(UsageSnapshot)
    case usageUpdated([UsageBucket])
    case usageScan(UsageScan)
    case usageRoots([String: String])
    case favorites([Favorite])
    case snoozes([String: SnoozeEntry])
    case portConflicts([PortConflict])
    case history(HistoryEvent)
    case ignored(String)
}

public struct ServerMessage: Sendable, Equatable {
    public var seq: Int?
    public var direct: Bool
    public var events: [MonitorEvent]

    public init(seq: Int?, direct: Bool, events: [MonitorEvent]) {
        self.seq = seq
        self.direct = direct
        self.events = events
    }
}

public enum MonitorWire {
    private struct RawMessage: Decodable {
        var seq: Int?
        var direct: Bool?
        var events: [JSONValue]?
    }

    private struct Buckets: Decodable { var buckets: [UsageBucket] }
    private struct Roots: Decodable { var roots: [String: String] }
    private struct Favorites: Decodable { var favorites: [Favorite] }
    private struct Snoozes: Decodable { var snoozes: [String: SnoozeEntry] }

    public static func parse(_ data: Data) -> ServerMessage? {
        guard let raw = try? JSONDecoder().decode(RawMessage.self, from: data) else { return nil }
        let events = (raw.events ?? []).compactMap { event($0) }
        return ServerMessage(seq: raw.seq, direct: raw.direct ?? false, events: events)
    }

    public static func parse(_ text: String) -> ServerMessage? {
        parse(Data(text.utf8))
    }

    static func event(_ value: JSONValue) -> MonitorEvent? {
        guard let type = value["type"]?.string else { return nil }
        let payload = value["payload"] ?? .null
        switch type {
        case "snapshot":
            guard let snap = payload.decode(MonitorSnapshot.self) else { return .ignored(type) }
            return .snapshot(snap, raw: payload)
        case "terminal.created": return .terminalCreated(payload)
        case "terminal.updated": return .terminalUpdated(payload)
        case "terminal.removed": return payload["id"]?.string.map { .terminalRemoved($0) }
        case "agent.created": return .agentCreated(payload)
        case "agent.updated": return .agentUpdated(payload)
        case "agent.removed": return payload["id"]?.string.map { .agentRemoved($0) }
        case "activity": return payload.decode(ActivityEvent.self).map { .activity($0) } ?? .ignored(type)
        case "limits.updated": return payload.decode(PlanLimits.self).map { .limits($0) } ?? .ignored(type)
        case "codexLimits.updated": return payload.decode(PlanLimits.self).map { .codexLimits($0) } ?? .ignored(type)
        case "tool.span": return payload.decode(ToolSpan.self).map { .toolSpan($0) } ?? .ignored(type)
        case "toolSpans.data": return payload.decode(ToolSpansData.self).map { .toolSpans($0) } ?? .ignored(type)
        case "usage.reset": return payload.decode(UsageSnapshot.self).map { .usageReset($0) } ?? .ignored(type)
        case "usage.updated": return payload.decode(Buckets.self).map { .usageUpdated($0.buckets) } ?? .ignored(type)
        case "usage.scan": return payload.decode(UsageScan.self).map { .usageScan($0) } ?? .ignored(type)
        case "usage.roots": return payload.decode(Roots.self).map { .usageRoots($0.roots) } ?? .ignored(type)
        case "favorites.updated": return payload.decode(Favorites.self).map { .favorites($0.favorites) } ?? .ignored(type)
        case "snooze.updated": return payload.decode(Snoozes.self).map { .snoozes($0.snoozes) } ?? .ignored(type)
        case "resources": return payload.decode(ResourceConflicts.self).map { .portConflicts($0.conflicts ?? []) } ?? .ignored(type)
        default: return HistoryFeed.event(type: type, payload: payload).map { .history($0) } ?? .ignored(type)
        }
    }

    public static func resyncMessage() -> String { #"{"type":"resync"}"# }
}

public struct NotifyQuiet: Sendable, Equatable {
    public var enabled: Bool
    public var from: String
    public var to: String

    public init(enabled: Bool, from: String, to: String) {
        self.enabled = enabled
        self.from = from
        self.to = to
    }
}

public struct NotifyPatch: Sendable, Equatable {
    public var toast: Bool?
    public var kinds: [String: Bool]
    public var quiet: NotifyQuiet?
    public var stuckMinutes: Int?
    public var idleMinutes: Int?

    public init(toast: Bool? = nil, kinds: [String: Bool] = [:], quiet: NotifyQuiet? = nil, stuckMinutes: Int? = nil, idleMinutes: Int? = nil) {
        self.toast = toast
        self.kinds = kinds
        self.quiet = quiet
        self.stuckMinutes = stuckMinutes
        self.idleMinutes = idleMinutes
    }

    public var isEmpty: Bool { self == NotifyPatch() }

    var object: [String: Any] {
        var o: [String: Any] = ["type": "notify.update"]
        if let toast { o["toast"] = toast }
        if !kinds.isEmpty { o["kinds"] = kinds }
        if let quiet { o["quiet"] = ["enabled": quiet.enabled, "from": quiet.from, "to": quiet.to] }
        if let stuckMinutes { o["stuckMinutes"] = stuckMinutes }
        if let idleMinutes { o["idleMinutes"] = idleMinutes }
        return o
    }
}

public enum ClientCommand: Sendable, Equatable {
    case toolSpans(terminalId: String?)
    case alias(terminalId: String, alias: String?)
    case dismiss(terminalId: String)
    case favoriteToggle(terminalId: String)
    case note(terminalId: String, note: String?)
    case snooze(terminalId: String, minutes: Int?)
    case history
    case heatmap
    case timeline
    case toolStats(days: Int, project: String?)
    case sensitiveIgnore(project: String, rule: String, on: Bool)
    case promptSearchStart(searchId: String, query: String, days: Int, project: String?)
    case promptSearchCancel(searchId: String)
    case notifyUpdate(NotifyPatch)
    case notifyTest
    case presence(attentive: Bool, locale: String)

    public var json: String {
        let object: [String: Any] = {
            switch self {
            case .toolSpans(let t): t.map { ["type": "toolSpans.get", "terminalId": $0] } ?? ["type": "toolSpans.get"]
            case .alias(let t, let a): ["type": "terminal.alias", "terminalId": t, "alias": a.map { $0 as Any } ?? NSNull()]
            case .dismiss(let t): ["type": "terminal.dismiss", "terminalId": t]
            case .favoriteToggle(let t): ["type": "favorite.toggle", "terminalId": t]
            case .note(let t, let n): ["type": "terminal.note", "terminalId": t, "note": n.map { $0 as Any } ?? NSNull()]
            case .snooze(let t, let m): ["type": "terminal.snooze", "terminalId": t, "minutes": m.map { $0 as Any } ?? NSNull()]
            case .history: ["type": "history.get"]
            case .heatmap: ["type": "heatmap.get"]
            case .timeline: ["type": "timeline.get"]
            case .sensitiveIgnore(let p, let r, let on): ["type": "sensitive.ignore", "project": p, "rule": r, "on": on]
            case .toolStats(let d, let p): ["type": "toolstats.get", "days": d, "project": p.map { $0 as Any } ?? NSNull()]
            case .promptSearchStart(let id, let q, let d, let p): ["type": "promptSearch.start", "searchId": id, "query": q, "days": d, "project": p.map { $0 as Any } ?? NSNull()]
            case .promptSearchCancel(let id): ["type": "promptSearch.cancel", "searchId": id]
            case .notifyUpdate(let patch): patch.object
            case .notifyTest: ["type": "notify.test"]
            case .presence(let on, let locale): ["type": "client.presence", "attentive": on, "locale": locale]
            }
        }()
        let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
        return String(decoding: data, as: UTF8.self)
    }
}
