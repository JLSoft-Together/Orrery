import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools

extension AppModel {
    func resumeHandoff(root: String, name: String) {
        guard let line = HandoffResume.line(name), let tools = agentTools else { return }
        tools.closing()
        overlay = nil
        page = .workspace
        let tab = workspace.layout.openShell(title: L.s("launch.agent.claude"), cwd: root, command: "claude")
        tools.fill?.cancel()
        let fill = HandoffFill(line: line, ports: HandoffFill.Ports(
            sessions: { [weak self] in self?.monitor.state.orderedTerminals ?? [] },
            owner: { [weak self] pid in await self?.terminals.hub?.ownerOf(pid) },
            paneId: { [weak self] in self?.terminals.paneId(tab) },
            open: { [weak self] in self?.workspace.layout.allTabs.contains { $0.id == tab } ?? false },
            paste: { [weak self] text in self?.terminals.paste(text, tabId: tab) ?? false },
            gaveUp: { [weak self] text in
                guard let self else { return }
                self.queues.add(tab, text: text)
                self.showToast(ToastItem(.info, title: L.s("m13.handoff.queued"), seconds: 8))
            }
        ))
        tools.fill = fill
        fill.start()
    }
}
