import Foundation
import OrreryBridge
import OrreryUI

extension AppModel {
    @discardableResult
    public func pasteDroppedFiles(_ text: String) -> Bool {
        guard !text.isEmpty, overlay == nil, !settingsOpen else { return false }
        if page == .workspace, let tab = workspace.layout.focusedTab, TerminalWiring.isTerminal(tab), tabPaste()(text + " ", tab.id) { return true }
        let choices = dropTargets()
        switch AgentChoiceResolve.of(choices, focused: focusedAgentPane?.id) {
        case .none:
            showToast(ToastItem(.info, title: L.s("agentChoice.none"), tone: .status(.waiting), seconds: 4))
            return false
        case .one(let id):
            return fillDropped(text, into: id)
        case .ask:
            overlay = .agentChoice(AgentChoiceModel(choices: choices) { [weak self] id in
                self?.overlay = nil
                self?.fillDropped(text, into: id)
            })
            return true
        }
    }

    func dropTargets() -> [AgentChoice] {
        workspace.layout.allTabs.compactMap { tab in
            guard TerminalWiring.isTerminal(tab), isAgentPane(tab) else { return nil }
            let live = tab.session.flatMap { session($0) }
            let cwd = live?.cwd ?? tab.cwd ?? ""
            return AgentChoice(id: tab.id, title: live?.displayName ?? tab.title, project: (cwd as NSString).lastPathComponent, status: live?.status)
        }
    }

    @discardableResult
    private func fillDropped(_ text: String, into tabId: String) -> Bool {
        page = .workspace
        workspace.layout.activate(tabId)
        guard tabPaste()(text + " ", tabId) else {
            showToast(ToastItem(.info, title: L.s("drop.noTerminal"), tone: .status(.waiting), seconds: 4))
            return false
        }
        return true
    }
}
