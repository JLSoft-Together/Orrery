import Foundation
import OrreryBridge
import OrreryUI
import FeatureRail
import FeaturePalette

extension AppModel {
    public func commandItems() -> [PaletteItem] {
        var items: [PaletteItem] = CommandId.allCases.filter { $0 != .palette }.map { cmd in
            PaletteItem(id: cmd.rawValue, title: L.s(cmd.titleKey), icon: cmd.icon, shortcut: cmd.shortcut) { [weak self] in self?.perform(cmd) }
        }
        items += navigationItems()
        items.append(PaletteItem(id: "connect.phone", title: L.s("k1.card.phone.pair"), icon: .phone) { [weak self] in self?.openConnectSheet(.pairPhone) })
        items.append(PaletteItem(id: "connect.telegram", title: L.s("k1.card.telegram.connect"), icon: .send) { [weak self] in self?.openConnectSheet(.telegram) })
        for id in ThemeId.allCases {
            items.append(PaletteItem(id: "theme.\(id.rawValue)", title: L.s("cmd.theme"), subtitle: id.label, icon: .theme) { [weak self] in self?.theme.id = id })
        }
        if let tab = focusedAgentPane {
            items.append(PaletteItem(id: "agent.compact", title: L.s("compact.menu"), icon: .run) { [weak self] in self?.openCompact(tab: tab) })
        }
        return items
    }

    func jumpMachines() -> [JumpMachine] {
        rail.tree.machines.map { m in
            JumpMachine(id: m.id, name: m.name, projects: m.projects.map { p in
                JumpProject(id: p.id, name: p.name, worktrees: p.worktrees.map { w in
                    JumpWorktree(id: w.id, branch: w.name, sessions: w.sessions.map { s in
                        JumpSession(id: s.id, title: s.title, status: s.status, since: s.since, agents: s.agents.map(\.name))
                    })
                })
            })
        }
    }

    public func jumpItems() -> [PaletteItem] {
        JumpBuilder.items(jumpMachines()) { [weak self] machine, id in self?.openSession(SessionRef(machine: machine, id: id)) }
    }

    public func jumpModel() -> PaletteModel {
        let model = PaletteModel.jump(items: jumpItems())
        model.dismiss = { [weak self] in self?.overlay = nil }
        return model
    }
}

extension AppModel {
    public var paletteScopes: [PaletteScope] {
        [
            PaletteScope(id: "all", title: L.s("palette.scope.all")),
            PaletteScope(id: "sessions", title: L.s("palette.scope.sessions"), prefix: "@"),
            PaletteScope(id: "commands", title: L.s("palette.scope.commands"), prefix: ">"),
            PaletteScope(id: "projects", title: L.s("palette.scope.projects"), prefix: ":"),
            PaletteScope(id: "prompts", title: L.s("palette.scope.prompts"), prefix: ";"),
        ]
    }

    public var paletteHints: [(String, String)] {
        [("⇥", L.s("palette.hint.scope")), ("@", L.s("palette.scope.sessions")), (">", L.s("palette.scope.commands")), (":", L.s("palette.scope.projects")), (";", L.s("palette.scope.prompts"))]
    }

    public func paletteModel() -> PaletteModel {
        let model = PaletteModel(items: paletteItems())
        let root = toolCwd
        if let root, !root.isEmpty {
            model.loadFiles = { await Task.detached(priority: .userInitiated) { PaletteFiles.walk(root: root).files }.value }
        } else {
            model.setFiles([])
        }
        model.openFile = { [weak self] path in self?.openPaletteFile(path, root: root) }
        model.dismiss = { [weak self] in self?.overlay = nil }
        return model
    }

    func openPaletteFile(_ path: String, root: String?) {
        guard let root, !root.isEmpty else { return }
        openTool(.files, cwd: root)
        guard let tab = workspace.layout.allTabs.first(where: { $0.source == .files && $0.cwd == root }) else { return }
        let model = filesModel(for: tab)
        let full = path.hasPrefix("/") ? path : (root as NSString).appendingPathComponent(path)
        Task {
            await model.start()
            await model.open(full)
        }
    }

    public func paletteItems() -> [PaletteItem] {
        let commands = commandItems().map { item -> PaletteItem in
            var i = item
            i.scope = "commands"
            return i
        }
        let sessions = jumpItems().filter { $0.id.hasPrefix("s.") }.map { item -> PaletteItem in
            var i = item
            i.scope = "sessions"
            return i
        }
        return sessions + commands + projectItems() + promptItems()
    }
}
