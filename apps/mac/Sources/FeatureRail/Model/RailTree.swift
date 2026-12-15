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
    public var age: String
    public var agents: [RailAgentNode]
}

public struct RailBranchNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var sessions: [RailSessionNode]
}

public struct RailProjectNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var branches: [RailBranchNode]
    public var sessionCount: Int { branches.reduce(0) { $0 + $1.sessions.count } }
}

public struct RailMachineNode: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var online: Bool
    public var role: String?
    public var projects: [RailProjectNode]
    public var sessionCount: Int { projects.reduce(0) { $0 + $1.sessionCount } }
}

public struct RailTree: Sendable, Equatable {
    public var machines: [RailMachineNode]
    public var waitingCount: Int
    public var taskCount: Int

    public static func build(_ state: MonitorState, machine: String, online: Bool, noBranch: String, now: Date = Date()) -> RailTree {
        var byProject: [String: [String: [TerminalSession]]] = [:]
        var projectNames: [String: String] = [:]
        for t in state.orderedTerminals {
            let key = t.cwd ?? ""
            projectNames[key] = Format.lastPathComponent(t.cwd) ?? t.displayName
            byProject[key, default: [:]][t.gitBranch ?? noBranch, default: []].append(t)
        }
        let projects = byProject.keys.sorted { (projectNames[$0] ?? "", $0) < (projectNames[$1] ?? "", $1) }.map { key in
            let branches = byProject[key, default: [:]].keys.sorted().map { branch in
                let sessions = byProject[key, default: [:]][branch, default: []]
                    .sorted { ($0.lastActivityAt ?? "", $0.id) > ($1.lastActivityAt ?? "", $1.id) }
                    .map { session($0, state: state, now: now) }
                return RailBranchNode(id: "\(key)#\(branch)", name: branch, sessions: sessions)
            }
            return RailProjectNode(id: key, name: projectNames[key] ?? key, branches: branches)
        }
        let waiting = state.terminals.values.filter { $0.status == .waiting }.count
        let tasks = state.agents.values.filter { $0.role == .subagent && $0.status == .working }.count
        let local = RailMachineNode(id: "local", name: machine, online: online, role: nil, projects: projects)
        return RailTree(machines: [local], waitingCount: waiting, taskCount: tasks)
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
            age: Format.age(t.lastActivityAt ?? t.startedAt, now: now),
            agents: hierarchy(subs, mainId: main?.id)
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
