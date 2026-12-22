import Foundation
import OrreryBridge

extension RunModel {
    public static func ordered(_ list: [RunHistoryEntry]) -> [RunHistoryEntry] {
        list.sorted { $0.pinned != $1.pinned ? $0.pinned : $0.start > $1.start }
    }

    public func pin(_ entry: RunHistoryEntry) async {
        await change("ccm:run-history-pin", entry, [.bool(!entry.pinned)])
    }

    public func deleteHistory() async {
        guard let entry = historyDelete else { return }
        historyDelete = nil
        await change("ccm:run-history-delete", entry, [])
    }

    private func change(_ channel: String, _ entry: RunHistoryEntry, _ extra: [JSONValue]) async {
        guard let root = cwd else { return }
        historyNote = nil
        let r = await hub.call(channel, [.string(root), .string(entry.id)] + extra)
        guard cwd == root else { return }
        switch r {
        case .success(.bool(false)): historyNote = RunText.t("run.hist.refused")
        case .success(let v):
            if let e = v.opt("error") { historyNote = e }
            await loadHistory()
        case .failure(let e): historyNote = e.shown
        }
    }
}
