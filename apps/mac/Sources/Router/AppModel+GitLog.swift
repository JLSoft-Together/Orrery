import Foundation
import OrreryBridge
import FeatureWorkspace
import FeatureGit
import FeatureNotify

extension AppModel {
    func logModel(for tab: PaneTab) -> GitLogModel {
        if let m = toolModels.logs[tab.id] { return m }
        let m = GitLogModel(repo: tab.cwd ?? "", defaults: defaults, watcher: toolModels.watcher, channels: HubChannels(channels))
        m.unsaved = { [weak self] path in self?.editorDesk.unsaved(under: path) ?? false }
        m.push?.scanSecrets = { [weak self] in self?.settings.prefs.flag("secretGuard") ?? true }
        m.refsModel.mask = { NotificationText.mask($0) }
        m.openCurrent = { [weak self] path in self?.openPaletteFile(path, root: tab.cwd) }
        toolModels.logs[tab.id] = m
        return m
    }

    public func logModel(tabId: String) -> GitLogModel? { toolModels.logs[tabId] }

    func repoStatusLoaded(_ repo: String) {
        for tab in workspace.layout.allTabs where tab.source == .log && tab.cwd == repo {
            toolModels.logs[tab.id]?.refreshIfMoved()
        }
    }

    func refreshOpenLogs() {
        for model in toolModels.logs.values { model.refreshIfMoved() }
    }
}
