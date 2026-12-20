import Foundation
import FeatureGit
import FeatureFiles

@MainActor
final class ToolModelCache {
    static let sideKeep = 6
    var changes: [String: ChangesModel] = [:]
    var files: [String: FilesModel] = [:]
    var logs: [String: GitLogModel] = [:]
    private(set) var side: [String] = []

    func drop(_ tabId: String) {
        changes[tabId] = nil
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
