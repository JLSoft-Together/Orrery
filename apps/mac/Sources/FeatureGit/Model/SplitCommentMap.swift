import Foundation
import OrreryBridge
import OrreryUI

struct SplitCommentMap: Sendable, Equatable {
    private(set) var byOld: [Int: Int] = [:]
    private(set) var byNew: [Int: Int] = [:]

    init() {}

    init(rows: [CodeLine]) {
        for r in rows where r.tone != .meta && r.tone != .hunk {
            if let o = Int(r.gutter) { byOld[o] = r.id }
            if let n = Int(r.gutter2 ?? "") { byNew[n] = r.id }
        }
    }

    func id(for row: SplitRow, pane: SplitPane) -> Int? {
        switch row.kind {
        case .context, .added, .removed: pane == .left ? row.old.flatMap { byOld[$0] } : row.new.flatMap { byNew[$0] }
        default: nil
        }
    }
}

extension ChangesModel {
    public func splitSelected(_ row: SplitRow, _ pane: SplitPane) -> Bool {
        guard let sel = comments.selection, let id = commentMap.id(for: row, pane: pane) else { return false }
        return sel.contains(id)
    }

    public func selectSplit(_ row: SplitRow, _ pane: SplitPane, extend: Bool) {
        if let b = row.block { focusBlock(b) }
        guard let id = commentMap.id(for: row, pane: pane) else { return }
        comments.select(id, extend: extend)
    }
}
