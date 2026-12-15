import Foundation
import OrreryBridge

public struct RailAgentNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var status: SessionStatus
    public var model: String?
    public var children: [RailAgentNode]
}

public struct RailSessionNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var status: SessionStatus
    public var provider: Provider
    public var model: String?
    public var since: String?
    public var agents: [RailAgentNode]
    public var pinned = false
    public var snoozed = false
    public var noted = false
}

public struct RailWorktreeNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var path: String
    public var linked: Bool
    public var sessions: [RailSessionNode]
}

public struct RailProjectNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var worktrees: [RailWorktreeNode]
    public var starred = false
    public var sessionCount: Int { worktrees.reduce(0) { $0 + $1.sessions.count } }
}

public struct RailMachineNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var reach: MachineReach
    public var role: PeerRole?
    public var projects: [RailProjectNode]
    public var sessionCount: Int { projects.reduce(0) { $0 + $1.sessionCount } }
    public var isLocal: Bool { id == MachineInfo.localId }
}

public struct RailMachineInput: Sendable {
    public var info: MachineInfo
    public var state: MonitorState

    public init(info: MachineInfo, state: MonitorState) {
        self.info = info
        self.state = state
    }
}

public struct RailTree: Sendable, Equatable {
    public var machines: [RailMachineNode]
    public var waitingCount: Int
    public var taskCount: Int

    public static func build(
        _ inputs: [RailMachineInput], noBranch: String, now: Date = Date(), gitFile: ((String) -> String?)? = nil, worktrees: WorktreeTable? = nil,
        pins: Set<String> = [], favorites: Set<String> = [], pinOrder: [String] = []
    ) -> RailTree {
        let tree = buildTree(inputs, noBranch: noBranch, now: now, gitFile: gitFile, worktrees: worktrees)
        guard !pins.isEmpty || !favorites.isEmpty else { return tree }
        return RailMarks.apply(tree, inputs: inputs, pins: pins, favorites: favorites, order: pinOrder)
    }

    static func buildTree(_ inputs: [RailMachineInput], noBranch: String, now: Date, gitFile: ((String) -> String?)?, worktrees: WorktreeTable?) -> RailTree {
        var waiting = 0
        var tasks = 0
        let machines = inputs.map { input -> RailMachineNode in
            let state = input.state
            waiting += state.terminals.values.filter { $0.status == .waiting }.count
            tasks += state.agents.values.filter { $0.role == .subagent && $0.status == .working }.count
            let reader = input.info.isLocal ? gitFile : nil
            let table = input.info.isLocal ? worktrees : nil
            return RailMachineNode(
                id: input.info.id, name: input.info.name, reach: input.info.reach, role: input.info.role,
                projects: projects(state, noBranch: noBranch, now: now, gitFile: reader, table: table)
            )
        }
        return RailTree(machines: machines, waitingCount: waiting, taskCount: tasks)
    }

    static func projects(_ state: MonitorState, noBranch: String, now: Date, gitFile: ((String) -> String?)?, table: WorktreeTable? = nil) -> [RailProjectNode] {
        var resolved: [(TerminalSession, WorktreeInfo)] = state.orderedTerminals.map {
            ($0, WorktreeResolver.resolve($0.cwd, fallback: $0.displayName, gitFile: gitFile, table: table))
        }
        let realByName = Dictionary(resolved.filter { !$0.1.projectKey.hasPrefix("codex:") }.map { ($0.1.projectName, $0.1.projectKey) }, uniquingKeysWith: { a, _ in a })
        for i in resolved.indices where resolved[i].1.projectKey.hasPrefix("codex:") {
            if let key = realByName[resolved[i].1.projectName] { resolved[i].1.projectKey = key }
        }
        var byProject: [String: [String: [TerminalSession]]] = [:]
        var names: [String: String] = [:]
        var trees: [String: WorktreeInfo] = [:]
        for (t, info) in resolved {
            names[info.projectKey] = info.projectName
            let wkey = "\(info.path)#\(t.gitBranch ?? noBranch)"
            trees[wkey] = info
            byProject[info.projectKey, default: [:]][wkey, default: []].append(t)
        }
        return byProject.keys.sorted { (names[$0] ?? "", $0) < (names[$1] ?? "", $1) }.map { key in
            let groups = byProject[key, default: [:]]
            let worktrees = groups.keys.map { wkey -> RailWorktreeNode in
                let sessions = groups[wkey, default: []]
                    .sorted { ($0.lastActivityAt ?? "", $0.id) > ($1.lastActivityAt ?? "", $1.id) }
                let info = trees[wkey]!
                return RailWorktreeNode(
                    id: wkey, name: sessions.first?.gitBranch ?? noBranch, path: info.path, linked: info.linked,
                    sessions: sessions.map { session($0, state: state, now: now) }
                )
            }
            .sorted { ($0.linked ? 1 : 0, $0.name, $0.id) < ($1.linked ? 1 : 0, $1.name, $1.id) }
            return RailProjectNode(id: key, name: names[key] ?? key, worktrees: worktrees)
        }
    }

    static func session(_ t: TerminalSession, state: MonitorState, now: Date) -> RailSessionNode {
        let agents = state.agents(of: t.id)
        let main = agents.first { $0.role == .main }
        let subs = agents.filter { $0.role == .subagent }
        return RailSessionNode(
            id: t.id,
            title: t.displayName,
            status: t.status,
            provider: t.provider ?? main?.provider ?? .claude,
            model: Format.shortModel(main?.model),
            since: t.lastActivityAt ?? t.startedAt,
            agents: hierarchy(subs, mainId: main?.id),
            snoozed: SnoozeRules.isSnoozed(t, in: state.snoozes, now: now),
            noted: !(t.note ?? "").isEmpty
        )
    }

    static func hierarchy(_ subs: [Agent], mainId: String?) -> [RailAgentNode] {
        let ids = Set(subs.map(\.id))
        var children: [String: [Agent]] = [:]
        var roots: [Agent] = []
        for a in subs {
            if let p = a.parentId, ids.contains(p) { children[p, default: []].append(a) } else { roots.append(a) }
        }
        func node(_ a: Agent, depth: Int) -> RailAgentNode {
            let kids = depth < 8 ? (children[a.id] ?? []).map { node($0, depth: depth + 1) } : []
            return RailAgentNode(id: a.id, name: a.description ?? a.name ?? a.type ?? a.id, status: a.status, model: Format.shortModel(a.model), children: kids)
        }
        return roots.map { node($0, depth: 0) }
    }
}
