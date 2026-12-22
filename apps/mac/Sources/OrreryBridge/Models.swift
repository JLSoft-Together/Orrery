import Foundation

public enum SessionStatus: String, Sendable, Codable, CaseIterable {
    case working, waiting, idle, stale, error, done, unknown

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = SessionStatus.parse(raw)
    }

    public static func parse(_ raw: String) -> SessionStatus {
        switch raw {
        case "working": .working
        case "waiting": .waiting
        case "idle": .idle
        case "stale": .stale
        case "error", "cancelled": .error
        case "completed", "done": .done
        default: .unknown
        }
    }

    public var needsOwner: Bool { self == .waiting }
}

public enum Provider: String, Sendable, Codable {
    case claude, codex, shell, unknown

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = Provider(rawValue: raw) ?? .unknown
    }
}

public enum AgentRole: String, Sendable, Codable {
    case main, subagent

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = AgentRole(rawValue: raw) ?? .subagent
    }
}

public struct GitDiffStat: Sendable, Codable, Equatable {
    public var files: Int
    public var insertions: Int
    public var deletions: Int

    public init(files: Int, insertions: Int, deletions: Int) {
        self.files = files
        self.insertions = insertions
        self.deletions = deletions
    }
}

public struct LimitHit: Sendable, Codable, Equatable {
    public var resetsAt: String?

    public init(resetsAt: String? = nil) {
        self.resetsAt = resetsAt
    }
}

public struct TerminalSession: Sendable, Codable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var alias: String?
    public var cwd: String?
    public var provider: Provider?
    public var status: SessionStatus
    public var statusSince: String?
    public var waitingFor: String?
    public var gitBranch: String?
    public var claudeVersion: String?
    public var codexVersion: String?
    public var diff: GitDiffStat?
    public var startedAt: String?
    public var lastActivityAt: String?
    public var endedAt: String?
    public var processId: Int?
    public var note: String?
    public var compactingSince: String?
    public var compactTrigger: String?
    public var deniedCount: Int?
    public var deniedTools: [String]?
    public var limitHit: LimitHit?

    public init(
        id: String, title: String, cwd: String? = nil, provider: Provider? = nil, status: SessionStatus,
        waitingFor: String? = nil, gitBranch: String? = nil, lastActivityAt: String? = nil
    ) {
        self.id = id
        self.title = title
        self.cwd = cwd
        self.provider = provider
        self.status = status
        self.waitingFor = waitingFor
        self.gitBranch = gitBranch
        self.lastActivityAt = lastActivityAt
    }

    public var displayName: String { alias?.isEmpty == false ? alias! : title }
    public var isEnded: Bool { endedAt != nil || status == .done || status == .stale }
}

public struct Agent: Sendable, Codable, Equatable, Identifiable {
    public var id: String
    public var parentId: String?
    public var terminalId: String
    public var role: AgentRole
    public var provider: Provider?
    public var name: String?
    public var type: String?
    public var description: String?
    public var model: String?
    public var status: SessionStatus
    public var currentTool: String?
    public var currentToolSummary: String?
    public var startedAt: String?
    public var updatedAt: String?
    public var completedAt: String?
    public var currentToolStartedAt: String?
    public var contextTokens: Int?
    public var contextWindow: Int?
    public var contextPct: Double?
    public var cacheAt: String?
    public var cacheTtl: String?

    public init(
        id: String, parentId: String? = nil, terminalId: String, role: AgentRole, name: String? = nil,
        type: String? = nil, description: String? = nil, model: String? = nil, status: SessionStatus,
        currentTool: String? = nil
    ) {
        self.id = id
        self.parentId = parentId
        self.terminalId = terminalId
        self.role = role
        self.name = name
        self.type = type
        self.description = description
        self.model = model
        self.status = status
        self.currentTool = currentTool
    }
}

public struct ActivityData: Sendable, Codable, Equatable {
    public var title: String?
    public var tool: String?
    public var agentType: String?
    public var description: String?
    public var waitingFor: String?
    public var error: String?
    public var path: String?
    public var project: String?
    public var rule: String?
    public var file: String?

    public init(
        title: String? = nil, tool: String? = nil, agentType: String? = nil, description: String? = nil, waitingFor: String? = nil, error: String? = nil, path: String? = nil,
        project: String? = nil, rule: String? = nil, file: String? = nil
    ) {
        self.project = project
        self.rule = rule
        self.file = file
        self.title = title
        self.tool = tool
        self.agentType = agentType
        self.description = description
        self.waitingFor = waitingFor
        self.error = error
        self.path = path
    }
}

public struct ActivityEvent: Sendable, Codable, Equatable, Identifiable {
    public var id: String
    public var at: String
    public var kind: String
    public var terminalId: String?
    public var agentId: String?
    public var data: ActivityData?

    public init(id: String, at: String, kind: String, terminalId: String? = nil, agentId: String? = nil, data: ActivityData? = nil) {
        self.id = id
        self.at = at
        self.kind = kind
        self.terminalId = terminalId
        self.agentId = agentId
        self.data = data
    }
}

public struct LimitForecast: Sendable, Codable, Equatable {
    public var pctPerHour: Double
    public var fullAt: String?
    public var beforeReset: Bool?

    public init(pctPerHour: Double, fullAt: String? = nil, beforeReset: Bool? = nil) {
        self.pctPerHour = pctPerHour
        self.fullAt = fullAt
        self.beforeReset = beforeReset
    }
}

public struct LimitWindow: Sendable, Codable, Equatable {
    public var usedPct: Double
    public var resetsAt: String?
    public var forecast: LimitForecast?

    public init(usedPct: Double, resetsAt: String? = nil, forecast: LimitForecast? = nil) {
        self.usedPct = usedPct
        self.resetsAt = resetsAt
        self.forecast = forecast
    }
}

public struct PlanLimits: Sendable, Codable, Equatable {
    public var fiveHour: LimitWindow?
    public var sevenDay: LimitWindow?
    public var updatedAt: String?
    public var plan: String?

    public init(fiveHour: LimitWindow? = nil, sevenDay: LimitWindow? = nil, updatedAt: String? = nil, plan: String? = nil) {
        self.fiveHour = fiveHour
        self.sevenDay = sevenDay
        self.updatedAt = updatedAt
        self.plan = plan
    }
}

public struct MonitorSnapshot: Sendable, Codable, Equatable {
    public var terminals: [TerminalSession]
    public var agents: [Agent]
    public var activity: [ActivityEvent]
    public var limits: PlanLimits?
    public var codexLimits: PlanLimits?
    public var modelNames: [String: String]?
    public var usage: UsageSnapshot?
    public var favorites: [Favorite]?
    public var snoozes: [String: SnoozeEntry]?
    public var portConflicts: [PortConflict]?

    public init(terminals: [TerminalSession], agents: [Agent], activity: [ActivityEvent] = [], limits: PlanLimits? = nil) {
        self.terminals = terminals
        self.agents = agents
        self.activity = activity
        self.limits = limits
    }

    public static let empty = MonitorSnapshot(terminals: [], agents: [])
}

extension MonitorSnapshot {
    enum Keys: String, CodingKey { case terminals, agents, activity, limits, codexLimits, modelNames, usage, favorites, snoozes, portConflicts, resources }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        terminals = (try? c.decodeIfPresent(LossyArray<TerminalSession>.self, forKey: .terminals))?.items ?? []
        agents = (try? c.decodeIfPresent(LossyArray<Agent>.self, forKey: .agents))?.items ?? []
        activity = (try? c.decodeIfPresent(LossyArray<ActivityEvent>.self, forKey: .activity))?.items ?? []
        limits = try? c.decodeIfPresent(PlanLimits.self, forKey: .limits)
        codexLimits = try? c.decodeIfPresent(PlanLimits.self, forKey: .codexLimits)
        modelNames = try? c.decodeIfPresent([String: String].self, forKey: .modelNames)
        usage = try? c.decodeIfPresent(UsageSnapshot.self, forKey: .usage)
        favorites = (try? c.decodeIfPresent(LossyArray<Favorite>.self, forKey: .favorites))?.items
        snoozes = try? c.decodeIfPresent([String: SnoozeEntry].self, forKey: .snoozes)
        portConflicts = (try? c.decodeIfPresent(LossyArray<PortConflict>.self, forKey: .portConflicts))?.items
            ?? (try? c.decodeIfPresent(ResourceConflicts.self, forKey: .resources))?.conflicts
    }

    public func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: Keys.self)
        try c.encode(terminals, forKey: .terminals)
        try c.encode(agents, forKey: .agents)
        try c.encode(activity, forKey: .activity)
        try c.encodeIfPresent(limits, forKey: .limits)
        try c.encodeIfPresent(codexLimits, forKey: .codexLimits)
        try c.encodeIfPresent(modelNames, forKey: .modelNames)
        try c.encodeIfPresent(usage, forKey: .usage)
        try c.encodeIfPresent(favorites, forKey: .favorites)
        try c.encodeIfPresent(snoozes, forKey: .snoozes)
    }
}

struct LossyArray<T: Decodable>: Decodable {
    var items: [T]

    init(from decoder: any Decoder) throws {
        var c = try decoder.unkeyedContainer()
        var out: [T] = []
        while !c.isAtEnd {
            if let v = try? c.decode(T.self) { out.append(v) } else { _ = try? c.decode(JSONValue.self) }
        }
        items = out
    }
}
