import Foundation
import OrreryBridge

public enum RailRowKind: Sendable, Equatable {
    case machine(online: Bool, count: Int, role: String?)
    case project(count: Int)
    case branch(count: Int)
    case session(status: SessionStatus, provider: Provider, model: String?, age: String, hasChildren: Bool)
    case agent(status: SessionStatus, model: String?, hasChildren: Bool)
}

public struct RailRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var depth: Int
    public var kind: RailRowKind
    public var expanded: Bool
    public var sessionId: String?

    public var foldable: Bool {
        switch kind {
        case .machine, .project, .branch: true
        case .session(_, _, _, _, let c): c
        case .agent(_, _, let c): c
        }
    }
}

public enum RailFlatten {
    public static func rows(_ tree: RailTree, collapsed: Set<String>) -> [RailRow] {
        var out: [RailRow] = []
        for m in tree.machines {
            let mid = "m:\(m.id)"
            let mOpen = !collapsed.contains(mid)
            out.append(RailRow(id: mid, title: m.name, depth: 0, kind: .machine(online: m.online, count: m.sessionCount, role: m.role), expanded: mOpen))
            guard mOpen else { continue }
            for p in m.projects {
                let pid = "p:\(p.id)"
                let pOpen = !collapsed.contains(pid)
                out.append(RailRow(id: pid, title: p.name, depth: 1, kind: .project(count: p.sessionCount), expanded: pOpen))
                guard pOpen else { continue }
                for b in p.branches {
                    let bid = "b:\(b.id)"
                    let bOpen = !collapsed.contains(bid)
                    out.append(RailRow(id: bid, title: b.name, depth: 2, kind: .branch(count: b.sessions.count), expanded: bOpen))
                    guard bOpen else { continue }
                    for s in b.sessions {
                        let sid = "s:\(s.id)"
                        let sOpen = !s.agents.isEmpty && collapsed.contains(RailFlatten.openKey(sid))
                        out.append(RailRow(
                            id: sid, title: s.title, depth: 3,
                            kind: .session(status: s.status, provider: s.provider, model: s.model, age: s.age, hasChildren: !s.agents.isEmpty),
                            expanded: sOpen, sessionId: s.id
                        ))
                        if sOpen { appendAgents(s.agents, depth: 4, sessionId: s.id, collapsed: collapsed, into: &out) }
                    }
                }
            }
        }
        return out
    }

    public static func openKey(_ id: String) -> String { "open:\(id)" }

    public static func foldKey(_ id: String) -> String {
        id.hasPrefix("s:") || id.hasPrefix("a:") ? openKey(id) : id
    }

    static func appendAgents(_ agents: [RailAgentNode], depth: Int, sessionId: String, collapsed: Set<String>, into out: inout [RailRow]) {
        for a in agents {
            let aid = "a:\(a.id)"
            let open = !a.children.isEmpty && collapsed.contains(RailFlatten.openKey(aid))
            out.append(RailRow(id: aid, title: a.name, depth: depth, kind: .agent(status: a.status, model: a.model, hasChildren: !a.children.isEmpty), expanded: open, sessionId: sessionId))
            if open { appendAgents(a.children, depth: depth + 1, sessionId: sessionId, collapsed: collapsed, into: &out) }
        }
    }
}
