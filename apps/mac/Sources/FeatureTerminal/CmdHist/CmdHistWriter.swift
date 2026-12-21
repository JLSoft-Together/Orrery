import Foundation
import OrreryBridge

public actor CmdHistWriter {
    public typealias List = @Sendable (String) async -> [CmdHistEntry]?
    public typealias Add = @Sendable (String, HubHistoryEntry) async -> Void

    private struct Known {
        var seen: Set<UInt64>
        var floor: UInt64
    }

    private var known: [String: Known] = [:]

    public init() {}

    public func record(project: String, _ entries: [HubHistoryEntry], list: List, add: Add) async {
        if known[project] == nil {
            guard let stored = await list(project) else { return }
            if known[project] == nil {
                let at = stored.map(\.at)
                known[project] = Known(
                    seen: Set(at),
                    floor: stored.count >= CmdHistRules.maxRows ? (at.min() ?? 0) : 0
                )
            }
        }
        guard var state = known[project] else { return }
        var fresh: [HubHistoryEntry] = []
        for e in entries.sorted(by: { $0.at < $1.at }) {
            guard e.at >= state.floor, !state.seen.contains(e.at) else { continue }
            state.seen.insert(e.at)
            fresh.append(e)
        }
        known[project] = state
        for e in fresh { await add(project, e) }
    }
}
