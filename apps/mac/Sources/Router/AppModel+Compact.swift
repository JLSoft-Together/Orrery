import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools

extension AppModel {
    func isAgentPane(_ tab: PaneTab) -> Bool {
        if let ref = tab.session {
            guard ref.isLocal, let t = session(ref) else { return false }
            return t.provider != .unknown && !t.isEnded
        }
        guard tab.source == .shell, let command = tab.command else { return false }
        return AgentCommand.isAgent(command)
    }

    var focusedAgentPane: PaneTab? {
        workspace.focusedTab.flatMap { isAgentPane($0) ? $0 : nil }
    }

    func compactAction(_ tab: PaneTab) -> (() -> Void)? {
        guard isAgentPane(tab) else { return nil }
        return { [weak self] in self?.openCompact(tab: tab) }
    }

    func openCompact(tab: PaneTab) {
        guard isAgentPane(tab), let cwd = tab.session.flatMap({ session($0)?.cwd }) ?? tab.cwd, !cwd.isEmpty else { return }
        let id = tab.id
        presentCompact(cwd: cwd, target: .tab(id)) { [weak self] in
            await self?.paneSession(tabId: id)?.status == .working
        }
    }

    func openCompact(ref: SessionRef) {
        guard ref.isLocal, let t = session(ref), !t.isEnded, let cwd = t.cwd, !cwd.isEmpty else { return }
        presentCompact(cwd: cwd, target: .session(ref)) { [weak self] in
            self?.session(ref)?.status == .working
        }
    }

    func paneSession(tabId: String) async -> TerminalSession? {
        guard let tab = workspace.layout.allTabs.first(where: { $0.id == tabId }) else { return nil }
        if let ref = tab.session { return session(ref) }
        guard let pane = terminals.paneId(tabId), let hub = terminals.hub else { return nil }
        for t in monitor.state.orderedTerminals where !t.isEnded {
            guard let pid = t.processId else { continue }
            if await hub.ownerOf(pid) == pane { return t }
        }
        return nil
    }

    private func presentCompact(cwd: String, target: PaneTarget, isBusy: @escaping @MainActor () async -> Bool) {
        let model = CompactModel(root: cwd, hub: channels, isBusy: isBusy) { [weak self] text in
            guard let self, await self.paneInput.insert(text, into: target) == .pasted else { return false }
            self.revealFilled(target)
            return true
        }
        model.dismiss = { [weak self] in
            if case .handoffCompact = self?.overlay { self?.overlay = nil }
        }
        overlay = .handoffCompact(model)
    }

    private func revealFilled(_ target: PaneTarget) {
        switch target {
        case .tab(let id):
            page = .workspace
            workspace.layout.activate(id)
        case .session(let ref):
            openSession(ref)
        }
    }
}

extension WorkspaceHooks {
    func with(compact: @escaping (PaneTab) -> (() -> Void)?) -> WorkspaceHooks {
        var h = self
        h.compact = compact
        return h
    }
}
