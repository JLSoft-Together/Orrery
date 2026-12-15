#if DEBUG
import Foundation
import OrreryBridge
import FeatureGit
import FeatureLaunch
import FeatureOrbit

extension AppModel {
    public func debugDemoWorktree() {
        perform(.newSession)
        if case .newSession(let m) = overlay {
            m.worktree = true
            m.worktreeName = "feat/diff-notes"
        }
    }

    public func debugSummary() -> String {
        let s = monitor.state
        let d = orbit.detail
        let r = usage.report
        return [
            "connection=\(monitor.connection) sessions=\(s.terminals.count) agents=\(s.agents.count) spans=\(s.spans.count)",
            "orbit cards=\(orbit.cards.count) sections=\(orbit.sections.map { "\($0.title):\($0.cards.count)" }.joined(separator: ","))",
            "detail=\(d?.title ?? "-") lanes=\(d?.lanes.count ?? 0) files=\(d?.files.count ?? 0) events=\(d?.events.count ?? 0)",
            "quota=\(r.quotas.map { "\($0.provider.rawValue):\($0.windows.map { "\($0.id) \(Int($0.usedPct))%" })" }.joined(separator: " "))",
            "usage projects=\(r.projects.map { "\($0.name) \($0.tokens)" }.joined(separator: ",")) total=\(r.total.tokens)",
            "rail rows=\(rail.rows.count) pinned=\(pins.keys.count)",
        ].joined(separator: "\n")
    }

    public func debugDemoOrbit(_ scene: String) {
        orbit.layout = scene == "orbitList" ? .list : .grid
        orbit.grouping = scene == "orbitProject" ? .project : .status
        orbit.filter = OrbitFilter()
        if orbit.renaming != nil { orbit.cancelRename() }
        let terms = monitor.state.orderedTerminals
        let pick = terms.first { $0.status == .working && !state(of: MachineInfo.localId)!.agents(of: $0.id).filter { $0.role == .subagent }.isEmpty } ?? terms.first
        switch scene {
        case "usage":
            page = .usage
        case "orbitDetail", "rename", "renameCommit", "stopConfirm":
            page = .orbit
            if let p = pick {
                let ref = SessionRef(id: p.id)
                if orbit.selected != ref { orbit.select(ref) }
                if scene.hasPrefix("rename") { orbit.beginRename(ref) }
                if scene == "renameCommit" {
                    orbit.rename.draft = "QA renamed"
                    if let (r, alias) = orbit.endRename() { rename(r, alias: alias) }
                }
                if scene == "stopConfirm" { requestStop(ref) }
            }
        default:
            page = .orbit
            if orbit.selected != nil { orbit.select(orbit.selected) }
        }
    }

    public func debugDemoComments(confirm: Bool, root: String?) async {
        openTool(.changes, cwd: root)
        guard let id = workspace.focusedTab?.id else { return }
        try? await Task.sleep(for: .seconds(0.8))
        guard let m = changesModel(tabId: id) else { return }
        await m.load()
        m.cancelPending()
        let code = m.rows.filter { $0.tone == .added || $0.tone == .plain }.map(\.id)
        guard code.count > 4 else { return }
        if confirm {
            if let hunk = m.rows.lazy.compactMap({ m.hunk(forRow: $0.id) }).first { await m.hunkAction(hunk, .discard) }
            return
        }
        m.comments.clearAll()
        m.comments.select(code[1], extend: false)
        m.comments.select(code[3], extend: true)
        m.comments.draft = "Return the new state instead of re-reading the set."
        if let path = m.selected { m.comments.save(path: path, rows: m.rows) }
        m.comments.select(code[4], extend: false)
        m.comments.draft = "Bump version only when the set changed"
    }
}
#endif
