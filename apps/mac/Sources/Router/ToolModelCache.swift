import Foundation
import FeatureGit
import FeatureFiles

@MainActor
final class ToolModelCache {
    var changes: [String: ChangesModel] = [:]
    var files: [String: FilesModel] = [:]
    var logs: [String: GitLogModel] = [:]

    func drop(_ tabId: String) {
        changes[tabId] = nil
        files[tabId] = nil
        logs.removeValue(forKey: tabId)?.stop()
    }
}
