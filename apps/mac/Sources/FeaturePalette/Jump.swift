import Foundation
import OrreryBridge
import OrreryUI

public struct JumpSession: Sendable, Equatable {
    public var id: String
    public var title: String
    public var status: SessionStatus
    public var since: String?
    public var agents: [String]

    public init(id: String, title: String, status: SessionStatus, since: String? = nil, agents: [String] = []) {
        self.id = id
        self.title = title
        self.status = status
        self.since = since
        self.agents = agents
    }
}

public struct JumpWorktree: Sendable, Equatable {
    public var id: String
    public var branch: String
    public var sessions: [JumpSession]

    public init(id: String, branch: String, sessions: [JumpSession]) {
        self.id = id
        self.branch = branch
        self.sessions = sessions
    }
}

public struct JumpProject: Sendable, Equatable {
    public var id: String
    public var name: String
    public var worktrees: [JumpWorktree]

    public init(id: String, name: String, worktrees: [JumpWorktree]) {
        self.id = id
        self.name = name
        self.worktrees = worktrees
    }
}

public struct JumpMachine: Sendable, Equatable {
    public var id: String
    public var name: String
    public var projects: [JumpProject]

    public init(id: String, name: String, projects: [JumpProject]) {
        self.id = id
        self.name = name
        self.projects = projects
    }
}

public enum JumpBuilder {
    public static let worktreeRank = 4
    public static let projectRank = 5
    public static let machineRank = 6
    public static let agentsShown = 3

    public static func agentsNote(_ agents: [String]) -> String {
        agents.prefix(agentsShown).joined(separator: ", ")
    }

    public static func items(_ machines: [JumpMachine], open: @escaping (String, String) -> Void) -> [PaletteItem] {
        var sessions: [(String, PaletteItem)] = []
        var worktrees: [PaletteItem] = []
        var projects: [PaletteItem] = []
        var hosts: [PaletteItem] = []
        let multi = machines.count > 1
        for m in machines {
            var latestOfMachine: (String, JumpSession)?
            for p in m.projects {
                var latestOfProject: JumpSession?
                for w in p.worktrees {
                    let place = multi ? "\(m.name) / \(p.name) / \(w.branch)" : "\(p.name) / \(w.branch)"
                    for s in w.sessions {
                        var sub = place
                        let note = agentsNote(s.agents)
                        if !note.isEmpty { sub += ", \(note)" }
                        var item = PaletteItem(id: "s.\(m.id).\(s.id)", title: s.title, subtitle: sub, icon: Icon.status(s.status), tone: .status(s.status)) { open(m.id, s.id) }
                        item.rank = PaletteBridge.sessionBucket(s.status)
                        sessions.append((s.since ?? "", item))
                        if latestOfProject == nil || (s.since ?? "") > (latestOfProject?.since ?? "") { latestOfProject = s }
                        if latestOfMachine == nil || (s.since ?? "") > (latestOfMachine?.1.since ?? "") { latestOfMachine = (p.name, s) }
                    }
                    if let first = w.sessions.first {
                        var item = PaletteItem(
                            id: "w.\(m.id).\(w.id)", title: "\(p.name) / \(w.branch)",
                            subtitle: multi ? L.f("jump.worktree", m.name, w.sessions.count) : L.f("jump.worktree.local", w.sessions.count),
                            icon: .branch, tone: .tertiary
                        ) { open(m.id, first.id) }
                        item.rank = worktreeRank
                        worktrees.append(item)
                    }
                }
                if let s = latestOfProject {
                    var item = PaletteItem(id: "p.\(m.id).\(p.id)", title: p.name, subtitle: multi ? m.name : nil, icon: .folder, tone: .tertiary) { open(m.id, s.id) }
                    item.rank = projectRank
                    projects.append(item)
                }
            }
            if multi, let latest = latestOfMachine {
                var item = PaletteItem(id: "m.\(m.id)", title: m.name, subtitle: L.f("jump.machine", m.projects.count), icon: .device, tone: .tertiary) { open(m.id, latest.1.id) }
                item.rank = machineRank
                hosts.append(item)
            }
        }
        let ordered = sessions.enumerated().sorted { a, b in
            if a.element.1.rank != b.element.1.rank { return a.element.1.rank < b.element.1.rank }
            if a.element.0 != b.element.0 { return a.element.0 > b.element.0 }
            return a.offset < b.offset
        }.map(\.element.1)
        return (ordered + worktrees + projects + hosts).map { var i = $0; i.scope = "sessions"; return i }
    }
}

extension PaletteModel {
    public static func jump(items: [PaletteItem]) -> PaletteModel {
        let model = PaletteModel(items: items, files: [])
        model.lock = .sessions
        return model
    }
}
