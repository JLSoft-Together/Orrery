import Foundation
import OrreryBridge

enum RailMarks {
    static func apply(_ tree: RailTree, inputs: [RailMachineInput], pins: Set<String>, favorites: Set<String>, order pinOrder: [String] = []) -> RailTree {
        let rank = Dictionary(pinOrder.enumerated().map { ($0.element, $0.offset) }, uniquingKeysWith: { a, _ in a })
        var out = tree
        for mi in out.machines.indices {
            let machine = out.machines[mi].id
            let state = inputs.first { $0.info.id == machine }?.state
            let local = out.machines[mi].isLocal
            for pi in out.machines[mi].projects.indices {
                var starred = false
                for wi in out.machines[mi].projects[pi].worktrees.indices {
                    var sessions = out.machines[mi].projects[pi].worktrees[wi].sessions
                    for si in sessions.indices {
                        sessions[si].pinned = pins.contains(SessionPins.key(SessionRef(machine: machine, id: sessions[si].id)))
                        if local, let cwd = state?.terminals[sessions[si].id]?.cwd, favorites.contains(cwd) { starred = true }
                    }
                    let order = Dictionary(sessions.enumerated().map { ($0.element.id, $0.offset) }, uniquingKeysWith: { a, _ in a })
                    func pinRank(_ s: RailSessionNode) -> Int { rank[SessionPins.key(SessionRef(machine: machine, id: s.id))] ?? Int.max }
                    sessions.sort { a, b in
                        if a.pinned != b.pinned { return a.pinned }
                        if a.pinned, pinRank(a) != pinRank(b) { return pinRank(a) < pinRank(b) }
                        return (order[a.id] ?? 0) < (order[b.id] ?? 0)
                    }
                    out.machines[mi].projects[pi].worktrees[wi].sessions = sessions
                }
                out.machines[mi].projects[pi].starred = starred
            }
        }
        return out
    }
}
