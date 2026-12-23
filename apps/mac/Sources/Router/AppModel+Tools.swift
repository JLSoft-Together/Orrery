import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureGit
import FeatureFiles
import FeatureNotify
import FeatureSettings

extension AppModel {
    var toolCwd: String? {
        focusedLocalCwd ?? monitor.state.orderedTerminals.sorted { ($0.lastActivityAt ?? "") > ($1.lastActivityAt ?? "") }.first?.cwd
    }

    public func openTool(_ source: PaneSource, cwd: String?) {
        guard let cwd, !cwd.isEmpty else { return }
        page = .workspace
        let key = switch source {
        case .files: "files.tab"
        case .log: "log.tab"
        default: "changes.tab"
        }
        workspace.layout.openTool(source, title: L.f(key, Format.lastPathComponent(cwd) ?? cwd), cwd: cwd)
    }

    public func openTool(_ source: PaneSource, for tab: PaneTab) {
        let cwd = tab.session.flatMap { session($0)?.cwd } ?? tab.cwd
        if let ref = tab.session, !ref.isLocal { return }
        openTool(source, cwd: cwd)
    }

    public func viewDiff(_ ref: SessionRef) {
        guard ref.isLocal else { return }
        openTool(.changes, cwd: session(ref)?.cwd)
    }

    public func reviewWithCodex(_ ref: SessionRef) {
        guard ref.isLocal else { return }
        reviewWithCodex(cwd: session(ref)?.cwd)
    }

    public func reviewWithCodex(cwd: String?) {
        guard let cwd else { return }
        page = .workspace
        workspace.layout.openShell(title: L.f("review.tab", Format.lastPathComponent(cwd) ?? cwd), cwd: cwd, command: AgentCommand.codexReview)
    }

    func changesModel(for tab: PaneTab) -> ChangesModel {
        if let m = toolModels.changes[tab.id] { return m }
        let m = ChangesModel(repo: tab.cwd ?? "", git: git, defaults: defaults, watcher: toolModels.watcher, channels: HubChannels(channels))
        m.unsaved = { [weak self] path in self?.editorDesk.unsaved(under: path) ?? false }
        m.precommit = { [weak self] repo, paths in await self?.guardCommit(repo: repo, paths: paths) ?? true }
        m.onLoaded = { [weak self] repo in self?.repoStatusLoaded(repo) }
        toolModels.changes[tab.id] = m
        return m
    }

    func filesModel(for tab: PaneTab) -> FilesModel {
        if let m = toolModels.files[tab.id] { return m }
        let m = FilesModel(root: tab.cwd ?? "", source: files, desk: editorDesk)
        toolModels.files[tab.id] = m
        return m
    }

    public func filesModel(tabId: String) -> FilesModel? { toolModels.files[tabId] }
    public func changesModel(tabId: String) -> ChangesModel? { toolModels.changes[tabId] }

    public func appBecameActive() {
        syncPresence()
        worktrees.refreshAll()
        refreshOpenLogs()
        returnFromAway()
    }

    func notifyInputs(_ machines: [MachineState]) -> [NotifyInput] {
        machines.flatMap { m in
            let questions = hub.questions(machine: m.info.id)
            return m.state.orderedTerminals.map { t in
                let cwd = t.cwd ?? ""
                let root = m.info.isLocal ? (worktrees.table.lookup(cwd)?.main ?? cwd) : cwd
                let project = m.info.isLocal ? root : "\(m.info.id)|\(root)"
                return NotifyInput(
                    session: SessionRef(machine: m.info.id, id: t.id), project: project, terminal: t,
                    permission: questions[t.id]?.kind == .permission, external: m.info.isLocal && adopt.state.external.contains(t.id)
                )
            }
        }
    }

    public func showHelp() {
        openSettings("help")
    }

    func changesContext(for tab: PaneTab) -> ChangesContext {
        let repo = tab.cwd ?? ""
        return ChangesContext(
            review: { [weak self] in self?.reviewWithCodex(cwd: tab.cwd) },
            openLog: { [weak self] in self?.openTool(.log, cwd: tab.cwd) },
            targets: { [weak self] in self?.commentTargets(repo: repo) ?? [] },
            input: paneInput
        )
    }
}
