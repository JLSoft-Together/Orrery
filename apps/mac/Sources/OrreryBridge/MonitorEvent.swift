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
    case ignored(String)
}

public struct ServerMessage: Sendable, Equatable {
    public var seq: Int?
    public var direct: Bool
    public var events: [MonitorEvent]
}

public enum MonitorWire {
    private struct RawEvent: Decodable {
        var type: String
        var payload: JSONValue?
    }

    private struct RawMessage: Decodable {
        var seq: Int?
        var direct: Bool?
        var events: [JSONValue]?
    }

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
        default: return .ignored(type)
        }
    }

    public static func resyncMessage() -> String { #"{"type":"resync"}"# }
}
