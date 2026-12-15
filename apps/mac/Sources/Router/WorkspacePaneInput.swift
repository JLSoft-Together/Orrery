import Foundation
import OrreryBridge
import FeatureGit
import FeatureWorkspace

struct WorkspacePaneInput: PaneInput {
    let paste: @MainActor @Sendable (String, String) -> Bool
    var pasteSession: @MainActor @Sendable (String, SessionRef) -> Bool = { _, _ in false }
    let fallback: any PaneInput

    func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        switch target {
        case .tab(let id): return await paste(text, id) ? .pasted : .unavailable
        case .session(let ref):
            if await pasteSession(text, ref) { return .pasted }
            return await fallback.insert(text, into: target)
        }
    }
}

extension AppModel {
    public func useHub(_ hub: any TerminalHub) {
        terminals.hub = hub
        let terms = terminals
        let paste: @MainActor @Sendable (String, String) -> Bool = { text, id in terms.paste(text, tabId: id) }
        let pasteSession: @MainActor @Sendable (String, SessionRef) -> Bool = { [weak self] text, ref in
            guard let self else { return false }
            return self.workspace.layout.allTabs.contains { tab in tab.session == ref && terms.isLiveHub(tab.id) && terms.paste(text, tabId: tab.id) }
        }
        let pid: @Sendable (SessionRef) async -> Int? = { [weak self] ref in
            await MainActor.run { self?.session(ref)?.processId }
        }
        paneInput = WorkspacePaneInput(paste: paste, pasteSession: pasteSession, fallback: HubPaneInput(hub: hub, pid: pid))
    }

    func commentTargets(repo: String) -> [CommentTarget] {
        let root = projectRoot(repo)
        let tabs = workspace.layout.allTabs.filter { tab in
            guard tab.source == .shell, let cmd = tab.command, AgentCommand.isAgent(cmd), let cwd = tab.cwd else { return false }
            return projectRoot(cwd) == root
        }.map { CommentTarget(id: "tab:\($0.id)", title: $0.title, target: .tab($0.id)) }
        let sessions = monitor.state.orderedTerminals.filter { t in
            guard let cwd = t.cwd else { return false }
            return projectRoot(cwd) == root
        }.map { CommentTarget(id: "session:\($0.id)", title: $0.displayName, target: .session(SessionRef(id: $0.id))) }
        return tabs + sessions
    }

    func projectRoot(_ path: String) -> String {
        let clean = path.hasSuffix("/") && path.count > 1 ? String(path.dropLast()) : path
        return worktrees.table.lookup(clean)?.path ?? clean
    }
}
