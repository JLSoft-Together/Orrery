import Foundation
@preconcurrency import OrreryFFI

public struct CacheSignal: Sendable, Equatable {
    public var expiresAt: Date
    public var expired: Bool
    public var extraCost: Double?
    public var tokens: Int
}

public struct LaneSourceRow: Sendable, Codable, Equatable {
    public var id: String
    public var status: String
    public var cwd: String?
    public var provider: String?
    public var lastActivityAt: String?

    public init(id: String, status: String, cwd: String? = nil, provider: String? = nil, lastActivityAt: String? = nil) {
        self.id = id
        self.status = status
        self.cwd = cwd
        self.provider = provider
        self.lastActivityAt = lastActivityAt
    }
}

public struct BoardLane: Sendable, Codable, Equatable, Identifiable {
    public var key: String
    public var name: String
    public var provider: String?
    public var active: [String]
    public var ended: [String]
    public var needs: Double
    public var latest: Double

    public var id: String { key }
}

public struct ErrorLoop: Sendable, Equatable {
    public var failures: Int
    public var calls: Int
    public var tool: String?
}

public enum MonitorAttention {
    public static let loopWindow: TimeInterval = 5 * 60
    public static let loopMinFailures = 5

    public static func cache(agent: Agent?, terminal: TerminalSession, now: Date) -> CacheSignal? {
        guard let agent else { return nil }
        guard let c = OrreryFFI.monitorCacheState(
            cacheAt: agent.cacheAt, cacheTtl: agent.cacheTtl, contextTokens: agent.contextTokens.map { UInt64(max($0, 0)) },
            model: agent.model, terminalStatus: terminal.status.coreWord, nowMs: Int64(now.timeIntervalSince1970 * 1000)
        ) else { return nil }
        return CacheSignal(expiresAt: Date(timeIntervalSince1970: Double(c.expiresAtMs) / 1000), expired: c.expired, extraCost: c.extraCost, tokens: Int(c.tokens))
    }

    public static func usd(_ value: Double) -> String { OrreryFFI.monitorFormatUsd(value: value) }

    public static func lanes(_ rows: [LaneSourceRow], byAgent: Bool) -> [BoardLane] {
        guard let data = try? JSONEncoder().encode(rows) else { return [] }
        let out = OrreryFFI.monitorLanesJson(rowsJson: String(decoding: data, as: UTF8.self), byAgent: byAgent)
        return (try? JSONDecoder().decode([BoardLane].self, from: Data(out.utf8))) ?? []
    }

    public static func quiet(_ t: TerminalSession, now: Date, thresholdMinutes: Int) -> TimeInterval? {
        guard thresholdMinutes > 0, t.status == .working, let last = Format.date(t.lastActivityAt) else { return nil }
        let quiet = now.timeIntervalSince(last)
        return quiet >= Double(thresholdMinutes) * 60 ? quiet : nil
    }

    public static func loop(_ events: [ActivityEvent], now: Date) -> ErrorLoop? {
        var failures = 0
        var calls = 0
        var tools: [String: Int] = [:]
        for e in events where e.kind == "tool.started" || e.kind == "tool.failed" {
            guard let at = Format.date(e.at), now.timeIntervalSince(at) <= loopWindow else { continue }
            if e.kind == "tool.started" { calls += 1; continue }
            failures += 1
            tools[e.data?.tool ?? "", default: 0] += 1
        }
        guard failures >= loopMinFailures, failures * 2 >= calls else { return nil }
        let top = tools.max { ($0.value, $1.key) < ($1.value, $0.key) }?.key
        return ErrorLoop(failures: failures, calls: max(calls, failures), tool: top?.isEmpty == false ? top : nil)
    }
}

extension SessionStatus {
    var coreWord: String {
        switch self {
        case .done: "stale"
        default: rawValue
        }
    }
}
