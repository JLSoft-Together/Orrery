import Foundation
import Observation

public struct PlanRequest: Sendable, Equatable {
    public var id: String
    public var codex: Bool
    public var cwd: String
    public var watch: Bool
    public var stamp: String

    public init(id: String, codex: Bool = false, cwd: String, watch: Bool, stamp: String) {
        self.id = id
        self.codex = codex
        self.cwd = cwd
        self.watch = watch
        self.stamp = stamp
    }

    var sessionId: String { codex && id.hasPrefix("codex:") ? String(id.dropFirst(6)) : id }

    func args(op: String, gen: String? = nil) -> [JSONValue] {
        var o: [String: JSONValue] = ["op": .string(op), "key": .string("mac:\(id)"), "agent": .string(codex ? "codex" : "claude"), "session": .string(sessionId), "cwd": .string(cwd)]
        if let gen { o["gen"] = .string(gen) }
        return [.object(o)]
    }
}

struct PlanThrottle {
    static let gap: Duration = .seconds(3)
    static let idleGap: Duration = .seconds(10)

    private var last: [String: ContinuousClock.Instant] = [:]

    func wait(id: String, hadPlan: Bool, now: ContinuousClock.Instant) -> Duration {
        guard let t = last[id] else { return .zero }
        return max((hadPlan ? Self.gap : Self.idleGap) - (now - t), .zero)
    }

    mutating func mark(_ id: String, now: ContinuousClock.Instant) {
        last[id] = now
    }

    mutating func forget(_ id: String) {
        last[id] = nil
    }
}

@MainActor
@Observable
public final class PlanFeed {
    public static let debounce: Duration = .milliseconds(400)
    public static let scanCap = 12

    public private(set) var logs: [String: PlanLog] = [:] {
        didSet { revision &+= 1 }
    }
    @ObservationIgnored private var hub: ChannelHub?
    @ObservationIgnored public var onProgress: (() -> Void)?
    @ObservationIgnored private var stamps: [String: String] = [:]
    @ObservationIgnored private var running: Set<String> = []
    @ObservationIgnored private var again: [String: PlanRequest] = [:]
    @ObservationIgnored private var pending: [String: Task<Void, Never>] = [:]
    @ObservationIgnored private var latest: [String: PlanRequest] = [:]
    @ObservationIgnored private var planned: Set<String> = []
    @ObservationIgnored var throttle = PlanThrottle()
    @ObservationIgnored var now: () -> ContinuousClock.Instant = { .now }
    @ObservationIgnored private var revision = 0
    @ObservationIgnored private var turnCache: [String: (revision: Int, stale: Bool, turns: [PlanTurn])] = [:]

    public init() {}

    public func bind(_ hub: ChannelHub) {
        self.hub = hub
    }

    public func turns(for id: String, stale: Bool) -> [PlanTurn] {
        guard let log = logs[id] else { return [] }
        if let c = turnCache[id], c.revision == revision, c.stale == stale { return c.turns }
        let turns = log.turns(stale: stale)
        turnCache[id] = (revision, stale, turns)
        return turns
    }

    func isCurrent(_ r: PlanRequest) -> Bool {
        stamps[r.id] == r.stamp
    }

    func throttleWait(for id: String) -> Duration {
        throttle.wait(id: id, hadPlan: planned.contains(id), now: now())
    }

    public func progress(for id: String, stale: Bool) -> PlanProgress? {
        logs[id]?.progress(stale: stale)
    }

    public func scan(_ requests: [PlanRequest], live: Set<String>) {
        for id in logs.keys where !live.contains(id) {
            logs[id] = nil
            stamps[id] = nil
            planned.remove(id)
            latest[id] = nil
            turnCache[id] = nil
            throttle.forget(id)
        }
        for r in requests.prefix(Self.scanCap) where stamps[r.id] != r.stamp {
            guard pending[r.id] == nil else {
                latest[r.id] = r
                continue
            }
            let wait = throttleWait(for: r.id)
            pending[r.id] = Task { [weak self] in
                if wait > .zero { try? await Task.sleep(for: wait) }
                if let self, !Task.isCancelled {
                    await self.refresh(self.latest.removeValue(forKey: r.id) ?? r)
                }
                self?.pending[r.id] = nil
            }
        }
    }

    public func refresh(_ r: PlanRequest) async {
        try? await Task.sleep(for: Self.debounce)
        guard !Task.isCancelled, stamps[r.id] != r.stamp else { return }
        if running.contains(r.id) {
            again[r.id] = r
            return
        }
        running.insert(r.id)
        var next: PlanRequest? = r
        while let cur = next {
            await fetch(cur)
            next = again.removeValue(forKey: cur.id)
        }
        running.remove(r.id)
    }

    private func fetch(_ r: PlanRequest) async {
        guard let hub else { return }
        throttle.mark(r.id, now: now())
        let before = logs[r.id]?.progress(stale: false)
        var log = logs[r.id] ?? PlanLog()
        var ok = false
        if r.watch, log.isWatching, case .success(let reply) = await hub.call("ccm:chat", r.args(op: "poll", gen: log.gen)) {
            let result = await Task.detached { [log] in
                var l = log
                let applied = l.apply(poll: reply)
                return (l, applied)
            }.value
            log = result.0
            ok = result.1 == .applied
        }
        if !ok, case .success(let reply) = await hub.call("ccm:chat", r.args(op: "page")) {
            let result = await Task.detached { [log] in
                var l = log
                let applied = l.apply(page: reply)
                return (l, applied)
            }.value
            log = result.0
            ok = result.1
        }
        guard ok else { return }
        stamps[r.id] = r.stamp
        if log != logs[r.id] { logs[r.id] = log }
        if log.entries.values.contains(where: { if case .plan = $0.kind { true } else { false } }) {
            planned.insert(r.id)
        } else {
            planned.remove(r.id)
        }
        if log.progress(stale: false) != before { onProgress?() }
    }
}
