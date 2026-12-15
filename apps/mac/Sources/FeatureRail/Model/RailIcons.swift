import Foundation
import OrreryBridge

public struct RailIconRow: Sendable, Equatable, Identifiable {
    public enum Kind: Sendable, Equatable {
        case project(waiting: Int, expanded: Bool)
        case session(status: SessionStatus, provider: Provider)
    }

    public var id: String
    public var title: String
    public var kind: Kind
    public var session: SessionRef?
}

public enum RailIcons {
    public static func rows(_ tree: RailTree, collapsed: Set<String>) -> [RailIconRow] {
        var out: [RailIconRow] = []
        for m in tree.machines {
            let prefix = m.isLocal ? "" : "\(m.id)|"
            for p in m.projects {
                let pid = "p:\(prefix)\(p.id)"
                let open = !collapsed.contains(pid)
                let sessions = p.worktrees.flatMap(\.sessions)
                out.append(RailIconRow(
                    id: pid, title: p.name,
                    kind: .project(waiting: sessions.filter { $0.status == .waiting }.count, expanded: open), session: nil
                ))
                guard open else { continue }
                for s in sessions {
                    out.append(RailIconRow(
                        id: "s:\(prefix)\(s.id)", title: s.title,
                        kind: .session(status: s.status, provider: s.provider), session: SessionRef(machine: m.id, id: s.id)
                    ))
                }
            }
        }
        return out
    }
}
