import Foundation
import OrreryBridge
import OrreryUI

extension AppModel {
    func notifyLevelEntries(_ ref: SessionRef) -> [MenuEntry] {
        guard ref.isLocal, let cwd = session(ref)?.cwd else { return [] }
        let root = worktrees.table.lookup(cwd)?.main ?? cwd
        let roots = root == cwd ? [root] : [root, cwd]
        let current = settings.notifyLevels.level(for: cwd)
        let rows: [(NotifyLevel, Icon)] = [(.all, .notifications), (.waiting, .waiting), (.off, .snooze)]
        return rows.enumerated().map { i, row in
            MenuEntry(
                id: "notify-\(row.0.rawValue)", title: L.s("rail.project.notify.\(row.0.rawValue)"), icon: row.1,
                separatorBefore: i == 0, checked: current == row.0
            ) { [weak self] in self?.settings.notifyLevels.set(row.0, roots: roots) }
        }
    }
}
