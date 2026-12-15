import Foundation
import OrreryBridge

public struct CoreRailFacts: Sendable, Equatable {
    public var status: [SessionRef: SessionStatus]
    public var needs: Int?

    public init(status: [SessionRef: SessionStatus] = [:], needs: Int? = nil) {
        self.status = status
        self.needs = needs
    }

    public var isEmpty: Bool { status.isEmpty && needs == nil }
}

public enum CoreRailOverlay {
    public static func status(of state: String?) -> SessionStatus {
        switch state {
        case "failed": .error
        case "asked": .waiting
        case "working", "subagents", "starting": .working
        case "ended", "done": .done
        case "parked": .stale
        case "idle": .idle
        default: .unknown
        }
    }

    public static func facts(rows: [CoreRailItem], header: CoreHeader?, refOf: (String) -> SessionRef?) -> CoreRailFacts? {
        var status: [SessionRef: SessionStatus] = [:]
        for row in rows where row.isRow {
            guard let key = row.paneKey, let ref = refOf(key) else { continue }
            status[ref] = Self.status(of: row.state)
        }
        let facts = CoreRailFacts(status: status, needs: header?.needs)
        return facts.isEmpty ? nil : facts
    }

    public static func apply(_ tree: RailTree, facts: CoreRailFacts?) -> RailTree {
        guard let facts else { return tree }
        var out = tree
        if let needs = facts.needs { out.waitingCount = needs }
        guard !facts.status.isEmpty else { return out }
        for mi in out.machines.indices {
            let machine = out.machines[mi].id
            for pi in out.machines[mi].projects.indices {
                for wi in out.machines[mi].projects[pi].worktrees.indices {
                    for si in out.machines[mi].projects[pi].worktrees[wi].sessions.indices {
                        let id = out.machines[mi].projects[pi].worktrees[wi].sessions[si].id
                        if let s = facts.status[SessionRef(machine: machine, id: id)] {
                            out.machines[mi].projects[pi].worktrees[wi].sessions[si].status = s
                        }
                    }
                }
            }
        }
        return out
    }
}
