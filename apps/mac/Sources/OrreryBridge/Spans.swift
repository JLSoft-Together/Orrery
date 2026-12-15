import Foundation

public enum ToolOutcome: String, Sendable, Codable {
    case ok, error, interrupted, unknown

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = ToolOutcome(rawValue: raw) ?? .unknown
    }
}

public enum ToolAccess: String, Sendable, Codable {
    case edit, read, unknown

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = ToolAccess(rawValue: raw) ?? .unknown
    }
}

public struct ToolSpan: Sendable, Codable, Equatable, Identifiable {
    public var id: String
    public var terminalId: String
    public var agentId: String
    public var tool: String
    public var start: String
    public var end: String?
    public var outcome: ToolOutcome?
    public var path: String?
    public var access: ToolAccess?

    public init(
        id: String, terminalId: String, agentId: String, tool: String, start: String, end: String? = nil,
        outcome: ToolOutcome? = nil, path: String? = nil, access: ToolAccess? = nil
    ) {
        self.id = id
        self.terminalId = terminalId
        self.agentId = agentId
        self.tool = tool
        self.start = start
        self.end = end
        self.outcome = outcome
        self.path = path
        self.access = access
    }
}

public struct ToolSpansData: Sendable, Codable, Equatable {
    public var terminalId: String?
    public var since: String?
    public var spans: [ToolSpan]

    public init(terminalId: String? = nil, since: String? = nil, spans: [ToolSpan]) {
        self.terminalId = terminalId
        self.since = since
        self.spans = spans
    }

    enum Keys: String, CodingKey { case terminalId, since, spans }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        terminalId = try? c.decodeIfPresent(String.self, forKey: .terminalId)
        since = try? c.decodeIfPresent(String.self, forKey: .since)
        spans = (try? c.decodeIfPresent(LossyArray<ToolSpan>.self, forKey: .spans))?.items ?? []
    }
}

public struct SpanLog: Sendable, Equatable {
    public static let capPerTerminal = 600

    public private(set) var byTerminal: [String: [ToolSpan]] = [:]
    public private(set) var revision = 0

    public init() {}

    public static func == (a: SpanLog, b: SpanLog) -> Bool { a.revision == b.revision }

    public func spans(of terminalId: String) -> [ToolSpan] { byTerminal[terminalId] ?? [] }

    public var count: Int { byTerminal.values.reduce(0) { $0 + $1.count } }

    public mutating func upsert(_ span: ToolSpan) {
        var list = byTerminal[span.terminalId] ?? []
        if let i = list.lastIndex(where: { $0.id == span.id }) {
            list[i] = span
        } else {
            list.append(span)
            if list.count > Self.capPerTerminal { list.removeFirst(list.count - Self.capPerTerminal) }
        }
        byTerminal[span.terminalId] = list
        revision += 1
    }

    public mutating func replace(_ data: ToolSpansData) {
        let grouped = Dictionary(grouping: data.spans, by: \.terminalId).mapValues { list in
            Array(list.sorted { ($0.start, $0.id) < ($1.start, $1.id) }.suffix(Self.capPerTerminal))
        }
        if let t = data.terminalId {
            byTerminal[t] = grouped[t] ?? []
        } else {
            byTerminal = grouped
        }
        revision += 1
    }

    public mutating func drop(_ terminalId: String) {
        guard byTerminal.removeValue(forKey: terminalId) != nil else { return }
        revision += 1
    }
}

public struct Favorite: Sendable, Codable, Equatable {
    public var dir: String
    public var label: String

    public init(dir: String, label: String) {
        self.dir = dir
        self.label = label
    }
}
