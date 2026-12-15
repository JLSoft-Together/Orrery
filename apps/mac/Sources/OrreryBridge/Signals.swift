import Foundation

public struct SnoozeEntry: Sendable, Codable, Equatable {
    public var until: Double
    public var since: String?

    public init(until: Double, since: String? = nil) {
        self.until = until
        self.since = since
    }

    public var untilDate: Date { Date(timeIntervalSince1970: until / 1000) }

    public func active(at now: Date) -> Bool { untilDate > now }
}

public struct PortHolder: Sendable, Codable, Equatable {
    public var pid: Int
    public var name: String
    public var sessionId: String?

    public init(pid: Int, name: String, sessionId: String? = nil) {
        self.pid = pid
        self.name = name
        self.sessionId = sessionId
    }
}

public struct PortConflict: Sendable, Codable, Equatable, Identifiable {
    public static let showFor: TimeInterval = 15 * 60

    public var port: Int
    public var sessionId: String
    public var at: Double
    public var holder: PortHolder?

    public init(port: Int, sessionId: String, at: Double, holder: PortHolder? = nil) {
        self.port = port
        self.sessionId = sessionId
        self.at = at
        self.holder = holder
    }

    public var id: String { "\(sessionId):\(port):\(Int(at))" }
    public var atDate: Date { Date(timeIntervalSince1970: at / 1000) }

    public func fresh(at now: Date) -> Bool { now.timeIntervalSince(atDate) < Self.showFor }
}

struct ResourceConflicts: Decodable {
    var conflicts: [PortConflict]?

    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        conflicts = (try? c.decodeIfPresent(LossyArray<PortConflict>.self, forKey: .conflicts))?.items
    }

    enum Keys: String, CodingKey { case conflicts }
}

public enum SnoozeRules {
    public static let maxMinutes = 24 * 60
    public static let choices = [15, 60]

    public static func allowed(_ t: TerminalSession) -> Bool { t.status == .waiting && !t.isEnded }

    public static func entry(minutes: Int, now: Date, since: String?) -> SnoozeEntry? {
        guard (1...maxMinutes).contains(minutes) else { return nil }
        return SnoozeEntry(until: (now.timeIntervalSince1970 + Double(minutes) * 60) * 1000, since: since)
    }

    public static func isSnoozed(_ t: TerminalSession, in map: [String: SnoozeEntry], now: Date) -> Bool {
        guard let e = map[t.id], e.active(at: now) else { return false }
        return e.since == t.statusSince
    }
}

public enum NoteRules {
    public static let maxLength = 1000

    public static func clean(_ draft: String) -> String? {
        let text = String(draft.trimmingCharacters(in: .whitespacesAndNewlines).prefix(maxLength))
        return text.isEmpty ? nil : text
    }
}
