import Foundation
import OrreryBridge

public struct AwayFacts: Sendable, Equatable {
    public var started = 0
    public var ended = 0
    public var compactions = 0
    public var failedAgents = 0
    public var completedAgents = 0

    public var isEmpty: Bool { started + ended + compactions + failedAgents + completedAgents == 0 }

    public static func count(_ activity: [ActivityEvent], since: Date) -> AwayFacts {
        var f = AwayFacts()
        for e in activity {
            guard let at = Format.date(e.at), at >= since else { continue }
            switch e.kind {
            case "terminal.started": f.started += 1
            case "terminal.ended": f.ended += 1
            case "terminal.compacted": f.compactions += 1
            case "agent.failed": f.failedAgents += 1
            case "agent.completed": f.completedAgents += 1
            default: break
            }
        }
        return f
    }
}

public struct AwayEntry: Sendable, Equatable, Identifiable {
    public var ref: SessionRef
    public var title: String
    public var id: String { SessionPins.key(ref) }
}

public struct AwaySummary: Sendable, Equatable {
    public var since: Date
    public var until: Date
    public var waiting: [AwayEntry]
    public var done: [AwayEntry]
    public var failed: [AwayEntry]
    public var repeated: [AwayRepeat] = []
    public var facts: AwayFacts
    public var limitDelta: Int?

    public var minutes: Int { max(1, Int(until.timeIntervalSince(since) / 60)) }
}

public struct AwayRepeat: Sendable, Equatable, Identifiable {
    public var ref: SessionRef
    public var title: String
    public var count: Int
    public var id: String { SessionPins.key(ref) }
}

public struct AwayTracker: Sendable, Equatable {
    public static let minAway: TimeInterval = 120
    public static let repeatMin = 2

    public private(set) var awaySince: Date?
    private var limitAtLeave: Double?
    private var done: Set<SessionRef> = []
    private var failed: Set<SessionRef> = []
    private var errors: [SessionRef: Int] = [:]
    private var previous: [SessionRef: SessionStatus] = [:]

    public init() {}

    public mutating func leave(now: Date, limit: Double?) {
        guard awaySince == nil else { return }
        awaySince = now
        limitAtLeave = limit
        done = []
        failed = []
        errors = [:]
    }

    public mutating func observe(_ inputs: [OrbitMachineInput]) {
        var next: [SessionRef: SessionStatus] = [:]
        for input in inputs {
            for t in input.state.terminals.values {
                let ref = SessionRef(machine: input.info.id, id: t.id)
                let before = previous[ref]
                if awaySince != nil, before == .working {
                    if t.status == .idle || t.status == .done { done.insert(ref) }
                    if t.status == .error { failed.insert(ref) }
                }
                if awaySince != nil, t.status == .error, let before, before != .error { errors[ref, default: 0] += 1 }
                next[ref] = t.status
            }
        }
        previous = next
    }

    public mutating func back(now: Date, inputs: [OrbitMachineInput], limit: Double?) -> AwaySummary? {
        guard let since = awaySince else { return nil }
        awaySince = nil
        guard now.timeIntervalSince(since) >= Self.minAway else { return nil }
        var titles: [SessionRef: (String, String)] = [:]
        var waiting: [AwayEntry] = []
        var facts = AwayFacts()
        for input in inputs {
            for t in input.state.orderedTerminals {
                let ref = SessionRef(machine: input.info.id, id: t.id)
                titles[ref] = (t.displayName, t.statusSince ?? "")
                if t.status == .waiting, !t.isEnded, !SnoozeRules.isSnoozed(t, in: input.state.snoozes, now: now) {
                    waiting.append(AwayEntry(ref: ref, title: t.displayName))
                }
            }
            let f = AwayFacts.count(input.state.activity, since: since)
            facts.started += f.started
            facts.ended += f.ended
            facts.compactions += f.compactions
            facts.failedAgents += f.failedAgents
            facts.completedAgents += f.completedAgents
        }
        waiting.sort { (titles[$0.ref]?.1 ?? "", $0.id) < (titles[$1.ref]?.1 ?? "", $1.id) }
        let waitingRefs = Set(waiting.map(\.ref))
        func entries(_ set: Set<SessionRef>) -> [AwayEntry] {
            set.compactMap { ref in titles[ref].map { AwayEntry(ref: ref, title: $0.0) } }
                .filter { !waitingRefs.contains($0.ref) }
                .sorted { ($0.title, $0.id) < ($1.title, $1.id) }
        }
        let delta: Int? = {
            guard let limit, let before = limitAtLeave, limit > before else { return nil }
            let d = Int((limit - before).rounded())
            return d > 0 ? d : nil
        }()
        let repeated = errors.filter { $0.value >= Self.repeatMin }.compactMap { ref, n in titles[ref].map { AwayRepeat(ref: ref, title: $0.0, count: n) } }
            .sorted { ($1.count, $0.title) < ($0.count, $1.title) }
        let repeatedRefs = Set(repeated.map(\.ref))
        var summary = AwaySummary(since: since, until: now, waiting: waiting, done: entries(done), failed: entries(failed).filter { !repeatedRefs.contains($0.ref) }, facts: facts, limitDelta: delta)
        summary.repeated = repeated
        let quiet = summary.waiting.isEmpty && summary.done.isEmpty && summary.failed.isEmpty && repeated.isEmpty && facts.isEmpty && delta == nil
        return quiet ? nil : summary
    }
}
