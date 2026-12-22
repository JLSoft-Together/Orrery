import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension AppModel {
    static let regroupTitleMax = 40

    func regroupSession(_ ref: SessionRef) -> RegroupSession {
        let t = session(ref)
        return RegroupSession(ref: ref, title: t?.displayName ?? ref.id, cwd: ref.isLocal ? t?.cwd : nil)
    }

    func regroupBulkEntries(_ refs: [SessionRef]) -> [MenuEntry] {
        let local = refs.allSatisfy(\.isLocal)
        return [
            MenuEntry(id: "groupAll", title: L.s("bulk.group"), icon: .split, disabled: !local || !workspace.layout.canMerge(refs), separatorBefore: true) { [weak self] in
                guard let self else { return }
                self.page = .workspace
                self.workspace.layout.merge(refs.map(self.regroupSession))
            },
            MenuEntry(id: "ungroupAll", title: L.s("bulk.ungroup"), icon: .split, disabled: !local || !workspace.layout.canSplit(refs)) { [weak self] in
                self?.page = .workspace
                self?.workspace.layout.split(refs)
            },
        ]
    }

    func regroupEntries(_ ref: SessionRef) -> [MenuEntry] {
        guard ref.isLocal else { return [] }
        var out: [MenuEntry] = workspace.layout.moveTargets(ref).map { target in
            let tabs = target.group.tabs
            let title = (tabs.first { $0.id == target.group.activeId } ?? tabs.first)?.title ?? ""
            return MenuEntry(id: "moveTo.\(target.group.id)", title: L.f("rail.menu.moveTo", target.index + 1, String(title.prefix(Self.regroupTitleMax))), icon: .layouts) { [weak self] in
                guard let self else { return }
                self.page = .workspace
                self.workspace.layout.move(self.regroupSession(ref), toGroup: target.group.id)
            }
        }
        if workspace.layout.canSplit([ref]) {
            out.append(MenuEntry(id: "moveOut", title: L.s("rail.menu.moveOut"), icon: .expand) { [weak self] in
                self?.page = .workspace
                self?.workspace.layout.detach(ref)
            })
        }
        if !out.isEmpty { out[0].separatorBefore = true }
        return out
    }

    func agentEntries(_ ref: SessionRef, _ t: TerminalSession) -> [MenuEntry] {
        guard ref.isLocal, let cwd = t.cwd, !cwd.isEmpty else { return [] }
        var out: [MenuEntry] = []
        if t.provider != .unknown, !t.isEnded {
            out.append(MenuEntry(id: "compact", title: L.s("compact.menu"), icon: .run) { [weak self] in self?.openCompact(ref: ref) })
        }
        out.append(MenuEntry(id: "context", title: L.s("compact.sources"), icon: .read) { [weak self] in self?.openAgentTools(cwd: cwd, tab: .context) })
        if !out.isEmpty { out[0].separatorBefore = true }
        return out
    }
}
