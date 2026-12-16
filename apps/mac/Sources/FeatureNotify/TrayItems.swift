import Foundation
import OrreryBridge

public struct TrayEntry: Sendable, Equatable, Identifiable {
    public var ref: SessionRef
    public var title: String
    public var project: String
    public var since: Date?
    public var id: String { "\(ref.machine)|\(ref.id)" }

    public init(ref: SessionRef, title: String, project: String, since: Date?) {
        self.ref = ref
        self.title = title
        self.project = project
        self.since = since
    }
}

public struct TraySummary: Sendable, Equatable {
    public static let maxItems = 8

    public var waiting: [TrayEntry]
    public var total: Int
    public var running: Int
    public var errors: Int

    public init(waiting: [TrayEntry], total: Int, running: Int = 0, errors: Int = 0) {
        self.waiting = waiting
        self.total = total
        self.running = running
        self.errors = errors
    }

    public var badge: String? { total > 0 ? String(total) : nil }

    public var waitingJson: String {
        let rows = waiting.map { ["id": $0.id, "agent": "", "project": $0.project, "question": $0.title] }
        let object: [String: Any] = ["total": total, "running": running, "errors": errors, "rows": rows]
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])).flatMap { String(data: $0, encoding: .utf8) } ?? "{}"
    }

    public static func build(_ machines: [(info: MachineInfo, state: MonitorState)], now: Date = Date()) -> TraySummary {
        var all: [TrayEntry] = []
        var running = 0
        var errors = 0
        for m in machines {
            for t in m.state.orderedTerminals where !t.isEnded {
                if t.status == .working { running += 1 }
                if t.status == .error { errors += 1 }
            }
            for t in m.state.orderedTerminals where t.status == .waiting && !t.isEnded {
                if SnoozeRules.isSnoozed(t, in: m.state.snoozes, now: now) { continue }
                let ref = SessionRef(machine: m.info.id, id: t.id)
                all.append(TrayEntry(ref: ref, title: t.displayName, project: Format.lastPathComponent(t.cwd ?? "") ?? "", since: t.statusSince.flatMap(Format.date)))
            }
        }
        all.sort { ($0.since ?? .distantFuture, $0.id) < ($1.since ?? .distantFuture, $1.id) }
        return TraySummary(waiting: Array(all.prefix(maxItems)), total: all.count, running: running, errors: errors)
    }
}

public struct AttentionGate: Sendable, Equatable {
    private var last = 0

    public init() {}

    public mutating func shouldBounce(waiting: Int, active: Bool) -> Bool {
        defer { last = waiting }
        return !active && waiting > last
    }
}
