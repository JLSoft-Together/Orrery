import Foundation
import OrreryBridge
import FeatureWorkspace
import FeatureGit
import FeatureNotify

extension AppModel {
    func logModel(for tab: PaneTab) -> GitLogModel {
        if let m = toolModels.logs[tab.id] { return m }
        let m = GitLogModel(repo: tab.cwd ?? "", defaults: defaults, watcher: toolModels.watcher, channels: HubChannels(channels), git: git)
        m.unsaved = { [weak self] path in self?.editorDesk.unsaved(under: path) ?? false }
        m.push?.scanSecrets = { [weak self] in self?.settings.prefs.flag("secretGuard") ?? true }
        m.refsModel.mask = { NotificationText.mask($0) }
        m.rangeModel.mask = { NotificationText.mask($0) }
        m.mask = { NotificationText.mask($0) }
        wireRemote(m)
        m.openCurrent = { [weak self] path in self?.openPaletteFile(path, root: tab.cwd) }
        toolModels.logs[tab.id] = m
        return m
    }

    private func wireRemote(_ m: GitLogModel) {
        m.remote?.mask = { NotificationText.mask($0) }
        m.remote?.openWeb = { [weak self] url in self?.openExternalURL(url) }
        m.worktrees?.mask = { NotificationText.mask($0) }
        m.worktrees?.unsaved = { [weak self] path in self?.editorDesk.unsaved(under: path) ?? false }
        m.worktrees?.sessions = { [weak self] in self?.worktreeSessions() ?? [] }
        m.worktrees?.runCheck = { [weak self] path, title, script, done in
            guard let self else { return done(nil) }
            self.openCheckTerminal(path, title: title, script: script, done: done)
        }
        m.worktrees?.openTerminal = { [weak self] path, title, script in self?.openSetupTerminal(path, title: title, script: script) }
        let listener = channels.listen { [weak m] event in m?.remote?.receive(event) }
        m.onStop = { [weak channels] in channels?.unlisten(listener) }
    }

    func worktreeSessions() -> [WorktreeSession] {
        let terminals = monitor.state.orderedTerminals.compactMap { t in
            t.cwd.map { WorktreeSession(id: t.id, cwd: $0, title: t.title, status: t.status, ended: t.isEnded) }
        }
        let panes = workspace.layout.allTabs.compactMap { tab in
            tab.source == .shell ? tab.cwd.map { WorktreeSession(id: "pane." + tab.id, cwd: $0, title: tab.title, status: .idle) } : nil
        }
        return terminals + panes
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
