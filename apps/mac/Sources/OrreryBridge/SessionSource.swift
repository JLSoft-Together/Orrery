import Foundation

public enum ConnectionState: Sendable, Equatable {
    case connecting
    case live
    case offline(retryIn: Int)
    case fixture
}

public enum SourceUpdate: Sendable, Equatable {
    case state(ConnectionState)
    case message(ServerMessage)
}

public protocol SessionSource: Sendable {
    var label: String { get }
    func updates() -> AsyncStream<SourceUpdate>
    func send(_ text: String) async
}

public struct FixtureSource: SessionSource {
    public let label = "fixture"
    private let snapshot: MonitorSnapshot
    private let spans: [ToolSpan]

    public init(snapshot: MonitorSnapshot = SampleData.snapshot(), spans: [ToolSpan] = []) {
        self.snapshot = snapshot
        self.spans = spans
    }

    public func updates() -> AsyncStream<SourceUpdate> {
        let snap = snapshot
        let spans = spans
        return AsyncStream { cont in
            cont.yield(.state(.fixture))
            let raw = (try? JSONEncoder().encode(snap)).flatMap { try? JSONDecoder().decode(JSONValue.self, from: $0) } ?? .null
            var events: [MonitorEvent] = [.snapshot(snap, raw: raw)]
            if !spans.isEmpty { events.append(.toolSpans(ToolSpansData(spans: spans))) }
            cont.yield(.message(ServerMessage(seq: 1, direct: false, events: events)))
            cont.finish()
        }
    }

    public func send(_ text: String) async {}
}

public enum SourceFactory {
    public static func make(environment: [String: String] = ProcessInfo.processInfo.environment) -> any SessionSource {
        if environment["ORRERY_SOURCE"] == "fixture" {
            let scale = environment["ORRERY_FIXTURE_SCALE"].flatMap(FixtureScale.parse)
            let snap = scale.map { SampleData.scaled(sessions: $0.sessions, agents: $0.agents) } ?? SampleData.fixtureSnapshot()
            return FixtureSource(snapshot: snap, spans: SampleData.spans(for: snap))
        }
        let raw = environment["ORRERY_DEV_CORE_URL"] ?? "ws://127.0.0.1:4317/ws"
        guard let url = URL(string: raw) else { return FixtureSource() }
        return DevCoreSource(url: url)
    }
}

public enum FixtureScale {
    public static func parse(_ raw: String) -> (sessions: Int, agents: Int)? {
        let parts = raw.lowercased().split(separator: "x").compactMap { Int($0) }
        guard parts.count == 2, (1...500).contains(parts[0]), (1...50).contains(parts[1]) else { return nil }
        return (parts[0], parts[1])
    }
}
