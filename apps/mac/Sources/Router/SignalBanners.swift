import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureOrbit

struct SignalBanners: View {
    let app: AppModel

    var body: some View {
        let conflicts = app.portConflicts
        if app.awaySummary != nil || !conflicts.isEmpty {
            VStack(spacing: Space.sm) {
                if let s = app.awaySummary {
                    AwayBanner(summary: s, open: { app.openSession($0) }, dismiss: { app.awaySummary = nil })
                }
                if let c = conflicts.first {
                    PortConflictBanner(
                        conflict: c, more: conflicts.count - 1,
                        sessionTitle: app.monitor.state.terminals[c.sessionId]?.displayName,
                        holderTitle: c.holder?.sessionId.flatMap { app.monitor.state.terminals[$0]?.displayName },
                        view: { app.viewConflict(c) }, ignore: { app.ignoreConflict(c) }
                    )
                }
            }
        }
    }
}

extension AppModel {
    public var focusMode: Bool { page == .workspace && workspaceFocusMode }

    public var compactActions: OrbitActions {
        var a = orbitActions
        a.open = { [weak self] in self?.openFromCompact($0) }
        return a
    }

    public func projectItems() -> [PaletteItem] {
        var out: [PaletteItem] = []
        for m in rail.tree.machines {
            for p in m.projects {
                guard let w = p.worktrees.first, let s = w.sessions.first else { continue }
                let ref = SessionRef(machine: m.id, id: s.id)
                let needs = p.worktrees.flatMap(\.sessions).filter { $0.status == .waiting }.count
                let open = workspace.layout.allTabs.contains { tab in tab.session.map { r in p.worktrees.contains { $0.sessions.contains { $0.id == r.id } } && r.machine == m.id } ?? false }
                var parts = [m.isLocal ? nil : m.name, w.name, L.f("projects.sessions", p.sessionCount)].compactMap { $0 }
                if needs > 0 { parts.append(L.f("projects.needs", needs)) }
                if open { parts.append(L.s("projects.open")) }
                out.append(PaletteItem(
                    id: "p.\(m.id).\(p.id)", title: p.name, subtitle: parts.joined(separator: ", "),
                    icon: p.starred ? .star : .folder, tone: needs > 0 ? .status(.waiting) : .secondary
                ) { [weak self] in self?.openProject(ref) })
            }
        }
        return out
    }

    func openProject(_ ref: SessionRef) {
        overlay = nil
        openSession(ref)
    }
}
