import Foundation
import FeatureSettings
import FeatureWorkspace
import OrreryBridge

extension AppModel {
    nonisolated static func shareAgent(_ command: String?) -> String {
        guard let command, AgentCommand.isAgent(command) else { return "shell" }
        return command.split(separator: " ").first.map(String.init) ?? "shell"
    }

    func wireShare() {
        settings.remote.sharePanes = { [weak self] in
            guard let self else { return [] }
            return self.workspace.layout.allTabs.compactMap { tab in
                guard tab.source == .shell, self.terminals.isLiveHub(tab.id), let key = self.terminals.paneId(tab.id) else { return nil }
                return SharePane(key: key, agent: Self.shareAgent(tab.command), title: tab.title)
            }
        }
    }
}
