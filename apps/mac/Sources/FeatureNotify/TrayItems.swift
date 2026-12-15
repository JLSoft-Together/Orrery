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

    public init(waiting: [TrayEntry], total: Int) {
        self.waiting = waiting
        self.total = total
    }

    public var badge: String? { total > 0 ? String(total) : nil }

    public static func build(_ machines: [(info: MachineInfo, state: MonitorState)], now: Date = Date()) -> TraySummary {
        var all: [TrayEntry] = []
        for m in machines {
            for t in m.state.orderedTerminals where t.status == .waiting && !t.isEnded {
                if SnoozeRules.isSnoozed(t, in: m.state.snoozes, now: now) { continue }
                let ref = SessionRef(machine: m.info.id, id: t.id)
                all.append(TrayEntry(ref: ref, title: t.displayName, project: Format.lastPathComponent(t.cwd ?? "") ?? "", since: t.statusSince.flatMap(Format.date)))
            }
        }
        all.sort { ($0.since ?? .distantFuture, $0.id) < ($1.since ?? .distantFuture, $1.id) }
        return TraySummary(waiting: Array(all.prefix(maxItems)), total: all.count)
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
