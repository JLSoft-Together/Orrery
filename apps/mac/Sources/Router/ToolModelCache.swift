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

    var changes: [String: ChangesModel] = [:]
    var files: [String: FilesModel] = [:]
    var logs: [String: GitLogModel] = [:]
    private(set) var side: [String] = []

    func drop(_ tabId: String) {
        changes.removeValue(forKey: tabId)?.setVisible(false)
        files[tabId] = nil
        logs.removeValue(forKey: tabId)?.stop()
    }

    func keepSide(_ tabId: String) {
        if side.first == tabId { return }
        side.removeAll { $0 == tabId }
        side.insert(tabId, at: 0)
        while side.count > Self.sideKeep { drop(side.removeLast()) }
    }
}
