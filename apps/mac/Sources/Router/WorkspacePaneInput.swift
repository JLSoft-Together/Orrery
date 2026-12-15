import Foundation
import OrreryBridge
import FeatureGit
import FeatureWorkspace

struct WorkspacePaneInput: PaneInput {
    let paste: @MainActor @Sendable (String, String) -> Bool
    let fallback: any PaneInput

    func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        switch target {
        case .tab(let id): await paste(text, id) ? .pasted : .unavailable
        case .session: await fallback.insert(text, into: target)
        }
    }
}

extension AppModel {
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
