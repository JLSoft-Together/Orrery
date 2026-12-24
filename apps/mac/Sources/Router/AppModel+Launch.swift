import AppKit
import Foundation
import OrreryBridge
import OrreryUI
import FeatureDisk
import FeatureLaunch
import FeatureWorkspace

extension AppModel {
    func makeNewSession(preferring cwd: String?, adding: Bool = false) -> NewSessionModel {
        NewSessionModel(
            machines: adding ? launchMachines(adding: cwd) : launchMachines(), preferredProject: cwd, defaults: defaults, git: git, templates: launchTemplates,
            claudeLimits: monitor.state.limits, codexLimits: monitor.state.codexLimits,
            hooks: LaunchHooks(
                resume: { [weak self] in self?.resumeList(for: $0) ?? .none },
                isRepo: { [weak self] in self?.worktrees.table.lookup($0) != nil },
                stamp: { [weak self] in self?.history.revision ?? 0 },
                retry: { [weak self] in
                    self?.history.appeared()
                    self?.history.askIfNeeded()
                },
                accounts: { [weak self] in await self?.launchAccounts() },
                pickAccount: { [weak self] provider, id in await self?.pickLaunchAccount(provider: provider, id: id) ?? false }
            )
        )
    }

    func launchAccounts() async -> LaunchAccounts? {
        guard case .success(let value) = await channels.call("ccm:accounts-list", []) else { return nil }
        return LaunchAccounts.parse(value)
    }

    func pickLaunchAccount(provider: String, id: String) async -> Bool {
        noteAccountUse()
        let reply = await channels.call("ccm:accounts-pick", [.string(provider), .string(id)])
        guard !LaunchAccounts.isFailure(reply) else { return false }
        await shell.loadAccounts(channels)
        return true
    }

    func resumeList(for project: String) -> LaunchResumeList {
        let rows = history.data.all.filter { row in
            !row.live && (row.cwd.map { LaunchResume.belongs($0, to: project) } ?? false)
        }
        var items: [LaunchResumeItem] = []
        for row in rows.prefix(LaunchResume.maxShown) {
            let id = row.sessionId ?? row.id
            guard let provider = resumeProvider(for: row) else { continue }
            let state = HistoryResume.state(for: row, hasTerminals: history.hasTerminals)
            guard case .open(let command, let cwd) = HistoryResumePlan.plan(provider: provider, sessionId: id, cwd: row.cwd, state: state) else { continue }
            items.append(LaunchResumeItem(id: row.id, title: row.title, cwd: cwd, started: row.started, command: command))
        }
        return LaunchResumeList(items: items, loaded: history.feed.loaded)
    }
}

extension AppModel {
    public func showNewSession() {
        overlay = .newSession(makeNewSession(preferring: focusedLocalCwd))
    }

    public func launch(_ request: LaunchRequest) {
        overlay = nil
        guard request.machine == MachineInfo.localId else { return }
        page = .workspace
        if let resume = request.resume {
            if let open = workspace.layout.allTabs.first(where: { $0.command == resume.command }) {
                workspace.activate(open.id)
            } else {
                workspace.layout.openShell(title: resume.title, cwd: request.cwd, command: resume.command)
            }
        } else {
            workspace.layout.openShell(title: L.s("launch.agent.\(request.agent.rawValue)"), cwd: request.cwd, command: request.command)
        }
        if let project = request.project { LaunchRecent.record(project, defaults: defaults) }
        LaunchProjectDefaults.record(request, defaults: defaults)
        worktrees.refreshAll()
    }

    public func launchQuick(_ action: LaunchQuickAction) {
        switch action {
        case .files(let root):
            overlay = nil
            openTool(.files, cwd: root ?? NSHomeDirectory())
        case .changes(let repo):
            overlay = nil
            openTool(.changes, cwd: repo)
        case .log(let repo):
            overlay = nil
            openTool(.log, cwd: repo)
        case .browse:
            browseProject()
        case .open(let url):
            guard LaunchWebURL.isOpenable(url) else { return }
            overlay = nil
            openExternalURL(url)
        case .home:
            overlay = nil
            page = .workspace
            workspace.layout.openShell(title: L.s("launch.q.home"), cwd: NSHomeDirectory())
        }
    }

    func openExternalURL(_ url: URL) {
        NSWorkspace.shared.open(url)
    }

    func browseProjectItem() -> PaletteItem {
        PaletteItem(id: "p.browse", title: L.s("projects.browse"), subtitle: L.s("projects.browse.hint"), icon: .folder, scope: "projects") { [weak self] in
            self?.browseProject()
        }
    }

    func browseProject() {
        overlay = nil
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = L.s("projects.browse.open")
        panel.begin { [weak self] result in
            guard result == .OK, let url = panel.url else { return }
            let path = url.path
            Task { @MainActor in
                self?.openProjectTab(ProjectEntry(key: "dir|\(path)", name: Format.lastPathComponent(path) ?? path, root: path))
            }
        }
    }
}
