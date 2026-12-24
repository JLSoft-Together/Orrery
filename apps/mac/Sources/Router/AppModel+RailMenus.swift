import AppKit
import OrreryBridge
import OrreryUI
import FeatureLaunch
import FeatureRail
import FeatureWorkspace

extension AppModel {
    public func addProject() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = L.s("projects.browse.open")
        panel.begin { [weak self] result in
            guard result == .OK, let url = panel.url else { return }
            let path = url.path
            Task { @MainActor in self?.newSession(in: path) }
        }
    }

    func newSession(in path: String) {
        overlay = .newSession(makeNewSession(preferring: path, adding: true))
    }

    func launchMachines(adding path: String?) -> [LaunchMachine] {
        var out = launchMachines()
        guard let path, let i = out.firstIndex(where: { $0.info.isLocal }), !out[i].projects.contains(where: { $0.path == path }) else { return out }
        out[i].projects.insert(LaunchProject(path: path, name: Format.lastPathComponent(path) ?? path), at: 0)
        return out
    }

    func openShell(in path: String, title: String? = nil) {
        page = .workspace
        workspace.layout.openShell(title: title ?? L.s("ws.shellTitle"), cwd: path)
    }

    public func railMachineMenu(_ id: String) -> [MenuEntry] {
        var out: [MenuEntry] = []
        if id == MachineInfo.localId {
            out.append(MenuEntry(id: "addProject", title: L.s("rail.project.add"), icon: .plus) { [weak self] in self?.addProject() })
            out.append(MenuEntry(id: "homeShell", title: L.s("rail.machine.homeShell"), icon: .terminal) { [weak self] in
                self?.openShell(in: NSHomeDirectory(), title: L.s("launch.q.home"))
            })
        }
        let projects = rail.tree.machines.first { $0.id == id }?.projects.count ?? 0
        guard projects > 0, !rail.filtering else { return out }
        out.append(MenuEntry(id: "foldAll", title: L.s("rail.machine.foldAll"), icon: .up, separatorBefore: !out.isEmpty) { [weak self] in
            self?.rail.foldProjects(machine: id, true)
        })
        out.append(MenuEntry(id: "unfoldAll", title: L.s("rail.machine.unfoldAll"), icon: .down) { [weak self] in
            self?.rail.foldProjects(machine: id, false)
        })
        return out
    }

    public func railWorktreeMenu(_ row: RailRow) -> [MenuEntry] {
        var out: [MenuEntry] = []
        let branch = row.title == L.s("rail.noBranch") ? nil : row.title
        let here = row.machine == MachineInfo.localId ? row.path.flatMap { $0.hasPrefix("/") ? $0 : nil } : nil
        if let here {
            out.append(MenuEntry(id: "newSession", title: L.s(branch == nil ? "rail.project.newSession" : "rail.branch.newSession"), icon: .plus) { [weak self] in self?.newSession(in: here) })
            out.append(MenuEntry(id: "shell", title: L.s("rail.project.shell"), icon: .terminal) { [weak self] in self?.openShell(in: here) })
            if worktrees.table.lookup(here) != nil {
                out.append(MenuEntry(id: "changes", title: L.s("cmd.changes"), icon: .diff) { [weak self] in self?.openTool(.changes, cwd: here) })
                out.append(MenuEntry(id: "log", title: L.s("cmd.gitLog"), icon: .history) { [weak self] in self?.openTool(.log, cwd: here) })
            }
        }
        if let branch {
            out.append(MenuEntry(id: "copyBranch", title: L.s("rail.branch.copy"), icon: .copy, separatorBefore: !out.isEmpty) { [weak self] in self?.copyNotice(branch) })
        }
        if let here {
            out.append(MenuEntry(id: "reveal", title: L.s("rail.menu.reveal"), icon: .folder, separatorBefore: branch == nil) { [weak self] in self?.revealFolder(here) })
        }
        return out
    }

    func folderEntries(_ ref: SessionRef) -> [MenuEntry] {
        guard ref.isLocal, let cwd = session(ref)?.cwd, !cwd.isEmpty else { return [] }
        let known = worktrees.table.lookup(cwd)
        let root = known?.main ?? cwd
        var out = [
            MenuEntry(id: "newSession", title: L.s("rail.project.newSession"), icon: .plus, separatorBefore: true) { [weak self] in self?.newSession(in: root) },
            MenuEntry(id: "shell", title: L.s("rail.project.shell"), icon: .terminal) { [weak self] in self?.openShell(in: root) },
        ]
        if known != nil {
            out.append(MenuEntry(id: "log", title: L.s("cmd.gitLog"), icon: .history) { [weak self] in self?.openTool(.log, cwd: root) })
        }
        out.append(MenuEntry(id: "reveal", title: L.s("rail.menu.reveal"), icon: .folder) { [weak self] in self?.revealFolder(root) })
        return out
    }
}
