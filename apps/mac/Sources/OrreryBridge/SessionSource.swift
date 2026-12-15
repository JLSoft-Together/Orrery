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

    public init(snapshot: MonitorSnapshot = SampleData.snapshot()) {
        self.snapshot = snapshot
    }

    public func updates() -> AsyncStream<SourceUpdate> {
        let snap = snapshot
        return AsyncStream { cont in
            cont.yield(.state(.fixture))
            let raw = (try? JSONEncoder().encode(snap)).flatMap { try? JSONDecoder().decode(JSONValue.self, from: $0) } ?? .null
            cont.yield(.message(ServerMessage(seq: 1, direct: false, events: [.snapshot(snap, raw: raw)])))
            cont.finish()
        }
    }

    public func send(_ text: String) async {}
}

public enum SourceFactory {
    public static func make(environment: [String: String] = ProcessInfo.processInfo.environment) -> any SessionSource {
        if environment["ORRERY_SOURCE"] == "fixture" { return FixtureSource(snapshot: SampleData.fixtureSnapshot()) }
        let raw = environment["ORRERY_DEV_CORE_URL"] ?? "ws://127.0.0.1:4317/ws"
        guard let url = URL(string: raw) else { return FixtureSource() }
        return DevCoreSource(url: url)
    }
}
