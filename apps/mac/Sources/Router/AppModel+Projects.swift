import Foundation
import AppKit
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace

extension AppModel {
    struct ProjectRow {
        var entry: ProjectEntry
        var ref: SessionRef
        var machine: String
        var worktree: String
    }

    func projectRows() -> [ProjectRow] {
        var rows: [ProjectRow] = []
        let openKeys = Set(workspace.layout.allTabs.compactMap { tab in tab.session.map { SessionPins.key($0) } })
        for m in rail.tree.machines {
            for p in m.projects {
                guard let w = p.worktrees.first, let s = w.sessions.first else { continue }
                let sessions = p.worktrees.flatMap(\.sessions)
                let key = "\(m.id)|\(p.id)"
                let last = sessions.compactMap { $0.since.flatMap(Format.date) }.max()
                projectForget.heal(key, lastActivity: last)
                guard !projectForget.isHidden(key, lastActivity: last) else { continue }
                let open = sessions.contains { openKeys.contains(SessionPins.key(SessionRef(machine: m.id, id: $0.id))) }
                let entry = ProjectEntry(
                    key: key, name: p.name, root: w.path, branch: w.name, starred: p.starred, open: open,
                    tabCount: p.sessionCount, needs: sessions.filter { $0.status == .waiting }.count,
                    errors: sessions.filter { $0.status == .error }.count, lastUsed: last
                )
                rows.append(ProjectRow(entry: entry, ref: SessionRef(machine: m.id, id: s.id), machine: m.isLocal ? "" : m.name, worktree: w.name))
            }
        }
        return rows
    }

    public func projectItems() -> [PaletteItem] {
        let rows = projectRows()
        let byKey = Dictionary(rows.map { ($0.entry.key, $0) }, uniquingKeysWith: { a, _ in a })
        let ranked: [PaletteItem] = ProjectSwitch.rank(rows.map(\.entry), mru: projectMRU.keys, query: "").compactMap { e in
            guard let row = byKey[e.key] else { return nil }
            var parts = [row.machine.isEmpty ? nil : row.machine, row.worktree, L.n("projects.sessions", e.tabCount)].compactMap { $0 }
            if e.needs > 0 { parts.append(L.f("projects.needs", e.needs)) }
            if e.open { parts.append(L.s("projects.open")) }
            let ref = row.ref
            let local = ref.isLocal
            return PaletteItem(
                id: "p.\(e.key)", title: e.name, subtitle: parts.joined(separator: ", "),
                icon: e.starred ? .star : .folder, tone: e.needs > 0 ? .status(.waiting) : .secondary, scope: "projects",
                alt: local ? { [weak self] in self?.openProjectTab(e) } : nil,
                forget: { [weak self] in self?.forgetProject(e) }
            ) { [weak self] in self?.openProject(ref, key: e.key) }
        }
        return ranked + [browseProjectItem()]
    }

    public var projectHints: [(String, String)] {
        [("↩", L.s("projects.hint.open")), ("⌘↩", L.s("projects.hint.newTab")), ("⇧⌫", L.s("projects.hint.forget")), ("⌃⌥P", L.s("projects.hint.step"))]
    }

    func openProject(_ ref: SessionRef, key: String) {
        overlay = nil
        projectMRU.touch(key)
        openSession(ref)
    }

    func openProjectTab(_ entry: ProjectEntry) {
        overlay = nil
        projectMRU.touch(entry.key)
        page = .workspace
        workspace.layout.openShell(title: entry.name, cwd: entry.root)
    }

    func forgetProject(_ entry: ProjectEntry) {
        projectForget.forget(entry.key)
        showToast(ToastItem(.project, title: L.f("projects.forgotten", entry.name), actionTitle: L.s("toast.undo")) { [weak self] in
            self?.projectForget.restore(entry.key)
        })
    }

    func openProjects() {
        if case .projects = overlay {
            stepProjects()
            return
        }
        let mods = NSEvent.modifierFlags
        projectsByKey = mods.contains(.control) && mods.contains(.option)
        overlay = .projects
    }

    func stepProjects() {
        if projectsByKey {
            paletteStep += 1
        } else {
            overlay = nil
        }
    }

    public func projectModifiersReleased() {
        guard case .projects = overlay, projectsByKey else { return }
        projectsByKey = false
        paletteCommit += 1
    }

    public func touchFocusedProject() {
        guard let tab = workspace.focusedTab, let ref = tab.session else { return }
        for m in rail.tree.machines where m.id == ref.machine {
            for p in m.projects where p.worktrees.contains(where: { $0.sessions.contains { $0.id == ref.id } }) {
                projectMRU.touch("\(m.id)|\(p.id)")
            }
        }
    }
}
