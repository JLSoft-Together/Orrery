import Foundation
import FeatureGit
import FeatureFiles
import OrreryBridge

@MainActor
final class ToolModelCache {
    static let sideKeep = 6
    let watcher: any RepoWatching

    init(watcher: any RepoWatching = FSEventsRepoWatcher()) {
        self.watcher = watcher
    }

    let ci = CiFeed()
    let limits = ShellLimits()
    var changes: [String: ChangesModel] = [:]
    var files: [String: FilesModel] = [:]
    var logs: [String: GitLogModel] = [:]
    var desk: EditorDesk?
    private(set) var side: [String] = []

    func drop(_ tabId: String) {
        changes.removeValue(forKey: tabId)?.setVisible(false)
        if let model = files[tabId], !model.isDirty {
            files[tabId] = nil
            model.close()
        }
        logs.removeValue(forKey: tabId)?.stop()
    }

    func keepSide(_ tabId: String) {
        if side.first == tabId { return }
        side.removeAll { $0 == tabId }
        side.insert(tabId, at: 0)
        while side.count > Self.sideKeep {
            guard let at = side.lastIndex(where: { files[$0]?.isDirty != true }), at > 0 else { return }
            drop(side.remove(at: at))
        }
    }
}
