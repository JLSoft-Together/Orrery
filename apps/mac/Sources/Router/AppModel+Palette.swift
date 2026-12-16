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
        for id in ThemeId.allCases {
            items.append(PaletteItem(id: "theme.\(id.rawValue)", title: L.s("cmd.theme"), subtitle: id.label, icon: .theme) { [weak self] in self?.theme.id = id })
        }
        return items
    }

    public func jumpItems() -> [PaletteItem] {
        var sessions: [PaletteItem] = []
        var worktrees: [PaletteItem] = []
        for m in rail.tree.machines {
            for p in m.projects {
                for w in p.worktrees {
                    let place = "\(m.name) / \(p.name)"
                    if let latest = w.sessions.first {
                        let ref = SessionRef(machine: m.id, id: latest.id)
                        worktrees.append(PaletteItem(
                            id: "w.\(m.id).\(w.id)", title: "\(p.name) / \(w.name)",
                            subtitle: L.f("jump.worktree", m.name, w.sessions.count), icon: .branch, tone: .tertiary
                        ) { [weak self] in self?.openSession(ref) })
                    }
                    for s in w.sessions {
                        let ref = SessionRef(machine: m.id, id: s.id)
                        var item = PaletteItem(
                            id: "s.\(m.id).\(s.id)", title: s.title, subtitle: "\(place) / \(w.name)",
                            icon: Icon.status(s.status), tone: .status(s.status)
                        ) { [weak self] in self?.openSession(ref) }
                        item.rank = PaletteBridge.sessionBucket(s.status)
                        sessions.append(item)
                    }
                }
            }
        }
        let needs = PaletteItem(id: "page.inbox", title: L.s("rail.needsYou"), subtitle: L.f("inbox.waiting", self.inbox.waitingCount), icon: .inbox, shortcut: CommandId.needsYou.shortcut) { [weak self] in
            self?.page = .inbox
        }
        return sessions + worktrees + [needs]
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
