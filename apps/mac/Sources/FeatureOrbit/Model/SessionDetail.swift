import Foundation
import OrreryBridge
import OrreryUI

public struct DetailLane: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var depth: Int
    public var main: Bool
    public var status: SessionStatus
    public var model: String?
    public var duration: String
    public var calls: Int
    public var tool: String?
    public var spec: TimelineSpec
}

public struct DetailFile: Sendable, Equatable, Identifiable {
    public var id: String { path }
    public var path: String
    public var name: String
    public var access: ToolAccess
    public var count: Int
}

public enum DetailEventKind: Sendable, Equatable {
    case tool(String), agentStarted, agentDone, status, started, other(String)
}

public struct DetailEvent: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: String
    public var clock: String
    public var kind: DetailEventKind
    public var agent: String?
    public var text: String?
    public var duration: String?
    public var failed: Bool
    public var open: Bool
}

public struct SessionDetail: Sendable, Equatable {
    public static let eventCap = 300

    public var ref: SessionRef
    public var title: String
    public var alias: String?
    public var project: String
    public var branch: String?
    public var cwd: String?
    public var machine: String
    public var isLocal: Bool
    public var provider: Provider
    public var model: String?
    public var status: SessionStatus
    public var detail: String?
    public var detailSince: String?
    public var since: String?
    public var started: String?
    public var note: String?
    public var diff: GitDiffStat?
    public var contextPct: Double?
    public var ended: Bool
    public var canStop: Bool
    public var lanes: [DetailLane]
    public var files: [DetailFile]
    public var events: [DetailEvent]
    public var spanCount: Int
    public var signals = CardSignals()
}

public enum SessionDetailBuilder {
    public static func build(
        _ t: TerminalSession, state: MonitorState, machine: MachineInfo, now: Date = Date(), stuckMinutes: Int = 10, ignoredSensitive: Set<String> = []
    ) -> SessionDetail {
        let agents = state.agents(of: t.id)
        let spans = state.spans.spans(of: t.id)
        let main = agents.first { $0.role == .main }
        let range = timeRange(t, agents: agents, spans: spans, now: now)
        return SessionDetail(
            ref: SessionRef(machine: machine.id, id: t.id), title: t.displayName, alias: t.alias,
            project: Format.lastPathComponent(t.cwd) ?? t.displayName, branch: t.gitBranch, cwd: t.cwd,
            machine: machine.name, isLocal: machine.isLocal, provider: t.provider ?? main?.provider ?? .claude,
            model: main?.model, status: t.status, detail: OrbitCardBuilder.detail(t, main: main),
            detailSince: OrbitCardBuilder.detailSince(t, main: main), since: t.statusSince ?? t.lastActivityAt, started: t.startedAt, note: t.note,
            diff: t.diff, contextPct: main?.contextPct, ended: t.isEnded,
            canStop: machine.isLocal && machine.reach == .online && !t.isEnded && (t.processId.map(ProcessGuard.allows) ?? false),
            lanes: lanes(agents, spans: spans, range: range, now: now),
            files: files(spans), events: events(spans, activity: state.activity(of: t.id), agents: agents, now: now),
            spanCount: spans.count,
            signals: CardSignalsBuilder.build(t, state: state, now: now, stuckMinutes: stuckMinutes, ignored: ignoredSensitive)
        )
    }

    static func ms(_ iso: String?) -> Double? { Format.date(iso).map { $0.timeIntervalSince1970 } }

    static func timeRange(_ t: TerminalSession, agents: [Agent], spans: [ToolSpan], now: Date) -> ClosedRange<Double> {
        let starts = [ms(t.startedAt)] + agents.map { ms($0.startedAt) } + spans.prefix(1).map { ms($0.start) }
        let from = starts.compactMap { $0 }.min() ?? now.timeIntervalSince1970 - 3600
        let to = t.isEnded ? (ms(t.endedAt) ?? ms(t.lastActivityAt) ?? now.timeIntervalSince1970) : now.timeIntervalSince1970
        return from...max(to, from + 1)
    }

    static func fraction(_ v: Double, _ r: ClosedRange<Double>) -> Double {
        (v - r.lowerBound) / (r.upperBound - r.lowerBound)
    }

    static func lanes(_ agents: [Agent], spans: [ToolSpan], range: ClosedRange<Double>, now: Date) -> [DetailLane] {
        let byAgent = Dictionary(grouping: spans, by: \.agentId)
        let ids = Set(agents.map(\.id))
        var children: [String: [Agent]] = [:]
        var roots: [Agent] = []
        for a in agents {
            if a.role != .main, let p = a.parentId, ids.contains(p) { children[p, default: []].append(a) } else { roots.append(a) }
        }
        roots.sort { ($0.role == .main ? 0 : 1, $0.startedAt ?? "", $0.id) < ($1.role == .main ? 0 : 1, $1.startedAt ?? "", $1.id) }
        var out: [DetailLane] = []
        func visit(_ a: Agent, depth: Int) {
            guard out.count < 400 else { return }
            out.append(lane(a, depth: depth, spans: byAgent[a.id] ?? [], range: range, now: now))
            guard depth < 8 else { return }
            for c in (children[a.id] ?? []).sorted(by: { ($0.startedAt ?? "", $0.id) < ($1.startedAt ?? "", $1.id) }) { visit(c, depth: depth + 1) }
        }
        for r in roots { visit(r, depth: r.role == .main ? 0 : 1) }
        return out
    }

    static func lane(_ a: Agent, depth: Int, spans: [ToolSpan], range: ClosedRange<Double>, now: Date) -> DetailLane {
        let live = a.status == .working || a.status == .waiting
        let start = ms(a.startedAt) ?? spans.compactMap { ms($0.start) }.min() ?? range.lowerBound
        let lastSpan = spans.compactMap { ms($0.end) ?? ms($0.start) }.max()
        let end = live ? range.upperBound : (ms(a.completedAt) ?? lastSpan ?? ms(a.updatedAt) ?? start)
        let marks = spans.suffix(120).compactMap { s -> TimelineMark? in
            ms(s.start).map { TimelineMark(at: fraction($0, range), failed: s.outcome == .error) }
        }
        let name = a.role == .main ? (a.name ?? a.type ?? a.id) : (a.description ?? a.type ?? a.name ?? a.id)
        return DetailLane(
            id: a.id, name: name, depth: depth, main: a.role == .main, status: a.status, model: Format.shortModel(a.model),
            duration: Format.duration(max(end - start, 0)), calls: spans.count, tool: live ? a.currentTool : nil,
            spec: TimelineSpec(start: fraction(start, range), end: fraction(end, range), status: a.status, open: live, marks: marks)
        )
    }

    static func files(_ spans: [ToolSpan]) -> [DetailFile] {
        var byPath: [String: DetailFile] = [:]
        for s in spans {
            guard let path = s.path, !path.isEmpty else { continue }
            var f = byPath[path] ?? DetailFile(path: path, name: Format.lastPathComponent(path) ?? path, access: .read, count: 0)
            f.count += 1
            if s.access == .edit { f.access = .edit }
            byPath[path] = f
        }
        return byPath.values.sorted { a, b in
            if (a.access == .edit) != (b.access == .edit) { return a.access == .edit }
            return a.count != b.count ? a.count > b.count : a.path < b.path
        }
    }

    static func events(_ spans: [ToolSpan], activity: [ActivityEvent], agents: [Agent], now: Date) -> [DetailEvent] {
        let names = Dictionary(agents.map { ($0.id, $0.role == .main ? nil : ($0.description ?? $0.type ?? $0.name)) }, uniquingKeysWith: { a, _ in a })
        var out: [DetailEvent] = spans.suffix(SessionDetail.eventCap).map { s in
            let end = Format.date(s.end)
            let start = Format.date(s.start)
            let secs = start.map { (end ?? now).timeIntervalSince($0) }
            return DetailEvent(
                id: "s:\(s.id)", at: s.start, clock: Format.clock(s.start), kind: .tool(s.tool), agent: names[s.agentId] ?? nil,
                text: s.path, duration: secs.map(Format.duration), failed: s.outcome == .error, open: s.end == nil
            )
        }
        for a in activity.suffix(SessionDetail.eventCap) {
            if a.kind == "tool.started", !spans.isEmpty { continue }
            let kind: DetailEventKind = switch a.kind {
            case "tool.started": .tool(a.data?.tool ?? "")
            case "agent.started": .agentStarted
            case "agent.completed": .agentDone
            case "terminal.status": .status
            case "terminal.started": .started
            default: .other(a.kind)
            }
            let text = a.data?.path ?? a.data?.description ?? a.data?.waitingFor ?? a.data?.error ?? a.data?.agentType ?? a.data?.title
            out.append(DetailEvent(
                id: "a:\(a.id)", at: a.at, clock: Format.clock(a.at), kind: kind, agent: a.agentId.flatMap { names[$0] ?? nil },
                text: text, duration: nil, failed: a.data?.error != nil, open: false
            ))
        }
        out.sort { ($0.at, $0.id) > ($1.at, $1.id) }
        return Array(out.prefix(SessionDetail.eventCap))
    }
}
