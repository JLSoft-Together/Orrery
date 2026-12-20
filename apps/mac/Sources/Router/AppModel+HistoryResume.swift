import Foundation
import OrreryBridge
import OrreryUI
import FeatureDisk
import FeatureWorkspace

public enum HistoryResumePlan: Equatable {
    case open(command: String, cwd: String)
    case blocked

    public static func command(provider: Provider, sessionId: String) -> String {
        provider == .codex ? "codex resume \(sessionId)" : "claude --resume \(sessionId)"
    }

    public static func plan(provider: Provider, sessionId: String?, cwd: String?, state: CoreResumeState?) -> HistoryResumePlan {
        guard state?.reason == nil, let sessionId, let cwd, !cwd.isEmpty else { return .blocked }
        let command = command(provider: provider, sessionId: sessionId)
        guard AgentCommand.isSafe(command) else { return .blocked }
        return .open(command: command, cwd: cwd)
    }
}

extension AppModel {
    func wireHistoryResume() {
        history.resume = { [weak self] row in self?.resumeHistory(row) }
    }

    func resumeProvider(for row: HistoryRow) -> Provider? {
        let id = row.sessionId ?? row.id
        let live = session(SessionRef(id: row.id))?.provider ?? session(SessionRef(id: id))?.provider
        return ResumeProvider.resolve(live: live, recorded: row.provider, model: row.model)
    }

    func resumeHistory(_ row: HistoryRow) {
        let id = row.sessionId ?? row.id
        guard let provider = resumeProvider(for: row) else {
            showToast(ToastItem(.error, title: L.s("history.resume.noProvider"), tone: .status(.error)))
            return
        }
        if let open = workspace.layout.allTabs.first(where: { $0.command?.hasSuffix(id) == true }) {
            page = .workspace
            workspace.activate(open.id)
            return
        }
        let state = HistoryResume.state(for: row, hasTerminals: history.hasTerminals)
        guard case .open(let command, let cwd) = HistoryResumePlan.plan(provider: provider, sessionId: id, cwd: row.cwd, state: state) else { return }
        page = .workspace
        workspace.layout.openShell(title: row.title, cwd: cwd, command: command)
        touchFocusedProject()
    }
}
