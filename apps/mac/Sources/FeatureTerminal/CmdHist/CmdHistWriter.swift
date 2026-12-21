import Foundation
import OrreryBridge

public actor CmdHistWriter {
    public typealias List = @Sendable (String) async -> [CmdHistEntry]?
    public typealias Add = @Sendable (String, HubHistoryEntry) async -> Void

    private struct Known {
        var seen: Set<UInt64>
        var floor: UInt64
        var newestAt: UInt64
        var newestCmd: String
    }

    private var known: [String: Known] = [:]
    private let tombstones: CmdHistTombstones

    public init(tombstones: CmdHistTombstones = CmdHistTombstones()) {
        self.tombstones = tombstones
    }

    public func forget(project: String, at: UInt64) {
        tombstones.add(project, at)
    }

    public func record(project: String, _ entries: [HubHistoryEntry], list: List, add: Add) async {
        if known[project] == nil {
            guard let stored = await list(project) else { return }
            if known[project] == nil {
                let at = stored.map(\.at)
                let newest = stored.max(by: { $0.at < $1.at })
                known[project] = Known(
                    seen: Set(at),
                    floor: stored.count >= CmdHistRules.maxRows ? (at.min() ?? 0) : 0,
                    newestAt: newest?.at ?? 0,
                    newestCmd: newest?.raw.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                )
            }
        }
        guard var state = known[project] else { return }
        let removed = tombstones.all(project)
        var fresh: [HubHistoryEntry] = []
        for e in entries.sorted(by: { $0.at < $1.at }) {
            guard e.at >= state.floor, !state.seen.contains(e.at), !removed.contains(e.at) else { continue }
            state.seen.insert(e.at)
            let text = e.command.trimmingCharacters(in: .whitespacesAndNewlines)
            if e.at < state.newestAt, text == state.newestCmd { continue }
            if e.at >= state.newestAt {
                state.newestAt = e.at
                state.newestCmd = text
            }
            fresh.append(e)
        }
        known[project] = state
        for e in fresh { await add(project, e) }
    }
}
