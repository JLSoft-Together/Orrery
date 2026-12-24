import Foundation
import OrreryBridge

public enum RailRowKind: Sendable, Equatable {
    case machine(reach: MachineReach, count: Int, role: PeerRole?, local: Bool)
    case project(count: Int)
    case worktree(count: Int, linked: Bool)
    case session(status: SessionStatus, provider: Provider, model: String?, since: String?, hasChildren: Bool)
    case agent(status: SessionStatus, model: String?, hasChildren: Bool)
}

public struct RailRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var depth: Int
    public var kind: RailRowKind
    public var expanded: Bool
    public var foldKey: String
    public var session: SessionRef?
    public var marked = false
    public var snoozed = false
    public var noted = false
    public var parent: String?
    public var machine: String?
    public var path: String?

    public var foldable: Bool {
        switch kind {
        case .machine, .project, .worktree: true
        case .session(_, _, _, _, let c): c
        case .agent(_, _, let c): c
        }
    }

    public var isSession: Bool {
        if case .session = kind { return true }
        return false
    }
}

public enum RailFlatten {
    public static func rows(_ tree: RailTree, collapsed: Set<String>) -> [RailRow] {
        var out: [RailRow] = []
        for m in tree.machines {
            let prefix = m.isLocal ? "" : "\(m.id)|"
            let mid = "m:\(m.id)"
            let mKey = m.reach == .offline ? openKey(mid) : mid
            let mOpen = m.reach == .offline ? collapsed.contains(mKey) : !collapsed.contains(mKey)
            out.append(RailRow(
                id: mid, title: m.name, depth: 0,
                kind: .machine(reach: m.reach, count: m.sessionCount, role: m.role, local: m.isLocal),
                expanded: mOpen, foldKey: mKey, machine: m.id
            ))
            guard mOpen else { continue }
            for p in m.projects {
                let pid = "p:\(prefix)\(p.id)"
                let pOpen = !collapsed.contains(pid)
                out.append(RailRow(id: pid, title: p.name, depth: 1, kind: .project(count: p.sessionCount), expanded: pOpen, foldKey: pid, session: p.worktrees.first?.sessions.first.map { SessionRef(machine: m.id, id: $0.id) }, marked: p.starred))
                guard pOpen else { continue }
                for w in p.worktrees {
                    let wid = "w:\(prefix)\(w.id)"
                    let wOpen = !collapsed.contains(wid)
                    out.append(RailRow(id: wid, title: w.name, depth: 2, kind: .worktree(count: w.sessions.count, linked: w.linked), expanded: wOpen, foldKey: wid, machine: m.id, path: w.path))
                    guard wOpen else { continue }
                    for s in w.sessions {
                        let sid = "s:\(prefix)\(s.id)"
                        let ref = SessionRef(machine: m.id, id: s.id)
                        let sOpen = !s.agents.isEmpty && collapsed.contains(openKey(sid))
                        out.append(RailRow(
                            id: sid, title: s.title, depth: 3,
                            kind: .session(status: s.status, provider: s.provider, model: s.model, since: s.since, hasChildren: !s.agents.isEmpty),
                            expanded: sOpen, foldKey: openKey(sid), session: ref, marked: s.pinned,
                            snoozed: s.snoozed, noted: s.noted, parent: wid
                        ))
                        if sOpen { appendAgents(s.agents, depth: 4, prefix: prefix, session: ref, collapsed: collapsed, into: &out) }
                    }
                }
            }
        }
        return out
    }

    public static func openKey(_ id: String) -> String { "open:\(id)" }

    static func appendAgents(_ agents: [RailAgentNode], depth: Int, prefix: String, session: SessionRef, collapsed: Set<String>, into out: inout [RailRow]) {
        for a in agents {
            let aid = "a:\(prefix)\(a.id)"
            let open = !a.children.isEmpty && collapsed.contains(openKey(aid))
            out.append(RailRow(
                id: aid, title: a.name, depth: depth,
                kind: .agent(status: a.status, model: a.model, hasChildren: !a.children.isEmpty),
                expanded: open, foldKey: openKey(aid), session: session
            ))
            if open { appendAgents(a.children, depth: depth + 1, prefix: prefix, session: session, collapsed: collapsed, into: &out) }
        }
    }
}

extension RailRow {
    public var model: String? {
        switch kind {
        case .session(_, _, let model, _, _): model
        case .agent(_, let model, _): model
        default: nil
        }
    }
}
