import Foundation
import FeatureSettings
import FeatureWorkspace
import OrreryBridge

extension AppModel {
    func wireShare() {
        settings.remote.sharePanes = { [weak self] in
            guard let self else { return [] }
            return self.workspace.layout.allTabs.compactMap { tab in
                guard tab.source == .shell, let cmd = tab.command, AgentCommand.isAgent(cmd), self.terminals.isLiveHub(tab.id), let key = self.terminals.paneId(tab.id) else { return nil }
                return SharePane(key: key, agent: cmd.split(separator: " ").first.map(String.init) ?? "", title: tab.title)
            }
        }
    }
}
