import Foundation

public struct LogBuffer: Sendable, Equatable {
    public static let cap = 5000

    public private(set) var lines: [RunLogLine] = []
    public private(set) var dropped = 0
    let capacity: Int

    public init(capacity: Int = LogBuffer.cap) {
        self.capacity = max(1, capacity)
    }

    public var count: Int { lines.count }
    public var isEmpty: Bool { lines.isEmpty }

    public mutating func append(_ new: [RunLogLine]) {
        lines.append(contentsOf: new)
        let over = lines.count - capacity
        if over > 0 {
            lines.removeFirst(over)
            dropped += over
        }
    }

    public mutating func clear() {
        lines.removeAll()
    }
}

public struct RunTracker: Sendable, Equatable {
    public private(set) var sessions: [String: RunSession] = [:]

    public init() {}

    public mutating func apply(_ e: RunEvent) {
        if case .session(let s) = e { sessions[s.id] = s }
    }

    public var current: RunSession? {
        sessions.values.max { $0.startedAt < $1.startedAt }
    }

    public var phase: RunPhase {
        current?.runState?.phase ?? .idle
    }

    public var liveId: String? {
        guard let s = current, s.runState?.isLive == true else { return nil }
        return s.id
    }

    public var progress: Double? {
        guard let s = current, let st = s.runState else { return nil }
        if let (n, t) = RunDTO.step(type: s.type, state: st) { return Double(n) / Double(t) }
        return st == .running ? 1 : nil
    }
}
