import Foundation
import OrreryBridge
import FeatureWorkspace
import FeatureUsage

indirect enum CoreLayoutNode: Encodable, Equatable {
    case pane(String)
    case split(CoreLayoutNode, CoreLayoutNode)

    enum Keys: String, CodingKey { case pane, dir, ratio, a, b }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: Keys.self)
        switch self {
        case .pane(let key):
            try c.encode(key, forKey: .pane)
        case .split(let a, let b):
            try c.encode("row", forKey: .dir)
            try c.encode(0.5, forKey: .ratio)
            try c.encode(a, forKey: .a)
            try c.encode(b, forKey: .b)
        }
    }

    static func chain(_ keys: [String]) -> CoreLayoutNode? {
        guard let first = keys.first else { return nil }
        guard keys.count > 1, let rest = chain(Array(keys.dropFirst())) else { return .pane(first) }
        return .split(.pane(first), rest)
    }
}

struct CoreRailTab: Encodable, Equatable {
    var key: String
    var root: CoreLayoutNode
    var focus: String
    var name: String?
}

struct CoreRailPane: Encodable, Equatable {
    var key: String
    var kind: String
    var preset: String
    var title: String
    var cwd: String?
    var terminalId: String?
    var state = "running"
}

struct CoreRailContext: Encodable, Equatable {
    var tabs: [CoreRailTab] = []
    var panes: [CoreRailPane] = []
    var activeKey: String?
    var labels: [String: String] = [:]
    var tabTitles: [String: String] = [:]
}

struct CoreInboxContext: Encodable, Equatable {
    var snoozed: [String] = []
}

struct CoreUsageQuery: Encodable, Equatable {
    var range: String
    var today: String
    var metric: String?
    var hidden: [String]?
    var project: String?
    var model: String?
    var selectedDay: String?
}

struct CorePaneFacts: @unchecked Sendable {
    var paneKey: @MainActor (PaneTab) -> String
    var preset: @MainActor (PaneTab) -> String
    var parked: @MainActor (PaneTab) -> Bool = { _ in false }
}

struct CoreSavedPane: Encodable, Equatable {
    var key: String
    var preset: String
    var kind: String
    var cwd: String?
    var parked: Bool?
    var sessionId: String?
    var origin: String?
}

struct CoreSavedWorkspace: Encodable, Equatable {
    var panes: [CoreSavedPane]
    var tabs: [CoreRailTab]
    var active: String?
    var seq: UInt64?
}

enum CoreContexts {
    @MainActor static func rail(_ layout: WorkspaceLayout, facts: CorePaneFacts) -> CoreRailContext {
        var ctx = CoreRailContext()
        for g in layout.groups {
            let keys = g.tabs.map { facts.paneKey($0) }
            guard let root = CoreLayoutNode.chain(keys) else { continue }
            let active = g.active.map { facts.paneKey($0) } ?? keys[0]
            ctx.tabs.append(CoreRailTab(key: g.id, root: root, focus: active))
            ctx.tabTitles[g.id] = g.active?.title ?? g.id
            for t in g.tabs {
                let key = facts.paneKey(t)
                ctx.panes.append(CoreRailPane(
                    key: key, kind: kind(t.source), preset: facts.preset(t), title: t.title, cwd: t.cwd,
                    terminalId: t.session.flatMap { $0.isLocal ? $0.id : nil },
                    state: facts.parked(t) ? "parked" : "running"
                ))
                ctx.labels[key] = t.title
            }
        }
        if let focused = layout.focusedTab { ctx.activeKey = facts.paneKey(focused) }
        return ctx
    }

    static func savedWorkspace(_ rail: CoreRailContext) -> CoreSavedWorkspace {
        CoreSavedWorkspace(
            panes: rail.panes.map { CoreSavedPane(key: $0.key, preset: $0.preset, kind: $0.kind, cwd: $0.cwd, parked: $0.state == "parked" ? true : nil) },
            tabs: rail.tabs,
            active: rail.tabs.first { $0.focus == rail.activeKey }?.key
        )
    }

    static func kind(_ source: PaneSource) -> String {
        switch source {
        case .session, .shell: "term"
        case .changes: "changes"
        case .files: "file"
        case .log: "log"
        }
    }

    static func inbox(snoozed: [String]) -> CoreInboxContext {
        CoreInboxContext(snoozed: snoozed.sorted())
    }

    static func usage(_ period: UsagePeriod, now: Date = Date(), calendar: Calendar = .current) -> CoreUsageQuery {
        var q = usage(UsageQuery(period: period), now: now, calendar: calendar)
        q.metric = nil
        q.hidden = nil
        return q
    }

    static func usage(_ query: UsageQuery, now: Date = Date(), calendar: Calendar = .current) -> CoreUsageQuery {
        let range: String = switch query.period {
        case .today: "today"
        case .week: "7d"
        case .month: "30d"
        case .all: "all"
        }
        let c = calendar.dateComponents([.year, .month, .day], from: now)
        let day = String(format: "%04d-%02d-%02d", c.year ?? 1970, c.month ?? 1, c.day ?? 1)
        return CoreUsageQuery(
            range: range, today: day, metric: query.metric.rawValue, hidden: query.hidden, project: query.project, model: query.model, selectedDay: query.selectedDay
        )
    }

    static func json<T: Encodable>(_ value: T) -> String {
        let enc = JSONEncoder()
        enc.outputFormatting = [.sortedKeys]
        return (try? enc.encode(value)).map { String(decoding: $0, as: UTF8.self) } ?? "{}"
    }
}
