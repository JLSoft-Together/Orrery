#if DEBUG
import Foundation
import OrreryBridge
import FeatureGit
import FeatureLaunch

extension AppModel {
    public func debugDemoWorktree() {
        perform(.newSession)
        if case .newSession(let m) = overlay {
            m.worktree = true
            m.worktreeName = "feat/diff-notes"
        }
    }

    public func debugDemoComments(confirm: Bool, root: String?) async {
        openTool(.changes, cwd: root)
        guard let id = workspace.focusedTab?.id else { return }
        try? await Task.sleep(for: .seconds(0.8))
        guard let m = changesModel(tabId: id) else { return }
        await m.load()
        m.cancelPending()
        let code = m.rows.filter { $0.tone == .added || $0.tone == .plain }.map(\.id)
        guard code.count > 4 else { return }
        if confirm {
            if let hunk = m.rows.lazy.compactMap({ m.hunk(forRow: $0.id) }).first { await m.hunkAction(hunk, .discard) }
            return
        }
        m.comments.clearAll()
        m.comments.select(code[1], extend: false)
        m.comments.select(code[3], extend: true)
        m.comments.draft = "Return the new state instead of re-reading the set."
        if let path = m.selected { m.comments.save(path: path, rows: m.rows) }
        m.comments.select(code[4], extend: false)
        m.comments.draft = "Bump version only when the set changed"
    }
}
#endif
