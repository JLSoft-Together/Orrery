import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools

extension AppModel {
    func readyAgentTools() -> AgentToolsModel {
        if let agentTools { return agentTools }
        let model = AgentToolsModel(hub: channels)
        agentTools = model
        return model
    }

    func openAgentTools(cwd explicit: String? = nil, tab: AgentTab? = nil) {
        guard let cwd = explicit ?? toolCwd else { return }
        let focused = workspace.focusedTab.flatMap(\.session).flatMap { ref in ref.isLocal ? session(ref) : nil }
        let current = focused?.cwd == cwd ? focused : nil
        var seen: Set<String> = [cwd]
        var others: [Checkout] = []
        for t in monitor.state.orderedTerminals where t.endedAt == nil {
            guard let dir = t.cwd, !dir.isEmpty, seen.insert(dir).inserted else { continue }
            others.append(Checkout(cwd: dir, label: Format.lastPathComponent(dir) ?? dir))
        }
        let model = readyAgentTools()
        model.resumeHandoff = { [weak self] in self?.resumeHandoff(root: $0, name: $1) }
        model.attach.insert = { [weak self] in self?.pasteFocused($0) }
        model.attach.canInsert = { [weak self] in self?.workspace.focusedTab != nil }
        model.attach.show(pane: workspace.focusedTab?.id, live: Set(workspace.layout.allTabs.map(\.id)))
        model.point(root: cwd, session: current?.id, others: others)
        if let tab { model.tab = tab }
        overlay = .agentTools
    }
}
