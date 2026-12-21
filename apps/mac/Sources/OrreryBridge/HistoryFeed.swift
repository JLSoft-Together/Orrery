import Foundation

public enum HistoryEvent: Sendable, Equatable {
    case data([String])
    case added(String)
    case timeline(String)
    case heatmap(String)
    case toolStats(String)
    case promptSearch(String)
}

public struct HistoryFeed: Sendable, Equatable {
    public private(set) var sessions: [String] = []
    private var ids: [String] = []
    public private(set) var loaded = false
    public private(set) var timeline: String?
    public private(set) var heatmap: String?
    public private(set) var toolStats: String?
    public private(set) var promptSearch: String?

    public init() {}

    public var isEmpty: Bool { sessions.isEmpty && heatmap == nil && toolStats == nil }

    mutating func apply(_ e: HistoryEvent) {
        switch e {
        case .data(let list):
            sessions = list
            ids = list.map(Self.idOf)
            loaded = true
        case .added(let record):
            guard loaded else { return }
            let id = Self.idOf(record)
            if let i = ids.firstIndex(of: id) {
                sessions.remove(at: i)
                ids.remove(at: i)
            }
            sessions.insert(record, at: 0)
            ids.insert(id, at: 0)
        case .timeline(let t): timeline = t
        case .heatmap(let h): heatmap = h
        case .toolStats(let t): toolStats = t
        case .promptSearch(let t): promptSearch = t
        }
    }

    mutating func invalidate() {
        loaded = false
    }

    static func idOf(_ record: String) -> String {
        guard let data = record.data(using: .utf8), let o = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return "" }
        return o["id"] as? String ?? ""
    }

    static func text(_ v: JSONValue) -> String {
        (try? JSONEncoder().encode(v)).map { String(decoding: $0, as: UTF8.self) } ?? "null"
    }

    static func event(type: String, payload: JSONValue) -> HistoryEvent? {
        switch type {
        case "history.data":
            guard case .array(let list)? = payload["sessions"] else { return nil }
            return .data(list.map(text))
        case "history.added": return .added(text(payload))
        case "timeline.data": return .timeline(text(payload))
        case "heatmap.data": return .heatmap(text(payload))
        case "toolstats.data": return .toolStats(text(payload))
        default: return nil
        }
    }
}
