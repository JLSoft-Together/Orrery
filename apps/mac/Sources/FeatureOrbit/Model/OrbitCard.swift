import Foundation
import OrreryBridge

public struct OrbitMachineInput: Sendable {
    public var info: MachineInfo
    public var state: MonitorState

    public init(info: MachineInfo, state: MonitorState) {
        self.info = info
        self.state = state
    }
}

public enum OrbitBucket: String, Sendable, CaseIterable {
    case needs, running, idle, ended

    public static func of(_ t: TerminalSession) -> OrbitBucket {
        if t.isEnded { return .ended }
        switch t.status {
        case .waiting: return .needs
        case .working: return .running
        default: return .idle
        }
    }

    public var icon: SessionStatus {
        switch self {
        case .needs: .waiting
        case .running: .working
        case .idle: .idle
        case .ended: .done
        }
    }
}

public struct FileAction: Sendable, Equatable {
    public var name: String
    public var path: String
    public var access: ToolAccess
}

public struct OrbitCard: Sendable, Equatable, Identifiable {
    public var id: String
    public var ref: SessionRef
    public var title: String
    public var project: String
    public var branch: String?
    public var machine: String
    public var isLocal: Bool
    public var provider: Provider
    public var model: String?
    public var status: SessionStatus
    public var bucket: OrbitBucket
    public var detail: String?
    public var detailSince: String?
    public var file: FileAction?
    public var subagents: [SessionStatus]
    public var diff: GitDiffStat?
    public var since: String?
    public var activity: String
    public var pinned: Bool
    public var contextPct: Double?
    public var cwd: String?
    public var note: String?
    public var snooze: SnoozeEntry?
    public var endedAt: String?
    public var processId: Int?
    public var contextTokens: Double?
    public var contextWindow: Double?
    public var subagentEntries: [SubagentEntry] = []

    public var needsOwner: Bool { bucket == .needs }
    public var failed: Bool { status == .error }

    public func snoozed(at now: Date) -> Bool { snooze?.active(at: now) ?? false }
}

public enum OrbitCardBuilder {
    public static func cards(_ inputs: [OrbitMachineInput], pins: Set<String>, now: Date = Date()) -> [OrbitCard] {
        inputs.flatMap { input in
            input.state.orderedTerminals.map { card($0, state: input.state, machine: input.info, pins: pins, now: now) }
        }
    }

    static func card(_ t: TerminalSession, state: MonitorState, machine: MachineInfo, pins: Set<String>, now: Date) -> OrbitCard {
        let ref = SessionRef(machine: machine.id, id: t.id)
        let agents = state.agents(of: t.id)
        let main = agents.first { $0.role == .main }
        let subs = agents.filter { $0.role == .subagent }
        let bucket = OrbitBucket.of(t)
        return OrbitCard(
            id: SessionPins.key(ref), ref: ref, title: t.displayName,
            project: Format.lastPathComponent(t.cwd) ?? t.displayName, branch: t.gitBranch,
            machine: machine.name, isLocal: machine.isLocal, provider: t.provider ?? main?.provider ?? .claude,
            model: Format.shortModel(main?.model), status: t.status, bucket: bucket,
            detail: detail(t, main: main), detailSince: detailSince(t, main: main),
            file: t.status == .working ? fileAction(state.spans.spans(of: t.id)) : nil,
            subagents: subs.map(\.status).sorted { rank($0) < rank($1) },
            diff: (t.diff?.files ?? 0) > 0 ? t.diff : nil,
            since: t.lastActivityAt ?? t.startedAt,
            activity: t.lastActivityAt ?? t.startedAt ?? "",
            pinned: pins.contains(SessionPins.key(ref)), contextPct: main?.contextPct, cwd: t.cwd,
            note: t.note, snooze: state.snoozes[t.id].flatMap { $0.since == t.statusSince ? $0 : nil },
            endedAt: t.endedAt, processId: t.processId,
            contextTokens: main?.contextTokens.map(Double.init), contextWindow: main?.contextWindow.map(Double.init),
            subagentEntries: subs.map(SubagentEntry.init)
        )
    }

    static func detail(_ t: TerminalSession, main: Agent?) -> String? {
        switch t.status {
        case .waiting: t.waitingFor.map { String($0.prefix(40)) }
        case .working: main?.currentTool
        default: nil
        }
    }

    static func detailSince(_ t: TerminalSession, main: Agent?) -> String? {
        switch t.status {
        case .waiting: t.statusSince
        case .working: main?.currentTool == nil ? nil : main?.currentToolStartedAt
        default: nil
        }
    }

    static func fileAction(_ spans: [ToolSpan]) -> FileAction? {
        guard let s = spans.last(where: { $0.end == nil && $0.path != nil }), let path = s.path else { return nil }
        return FileAction(name: Format.lastPathComponent(path) ?? path, path: path, access: s.access ?? .read)
    }

    static func rank(_ s: SessionStatus) -> Int {
        switch s {
        case .waiting: 0
        case .error: 1
        case .working: 2
        case .idle, .unknown: 3
        case .done, .stale: 4
        }
    }
}
