import Foundation
import OrreryBridge
import OrreryUI
import FeatureTerminal
import FeatureNotify

extension AppModel {
    func wireCmdHistory() {
        terminals.onHistory = { [weak self] tabId in
            guard let self, self.overlay == nil else { return }
            self.overlay = .cmdHistory(tabId)
        }
        terminals.onCommands = { [weak self] tabId, entries in self?.recordCommands(tabId: tabId, entries) }
    }

    func recordCommands(tabId: String, _ entries: [HubHistoryEntry]) {
        guard let project = CmdHistRules.project(workspace.layout.allTabs.first(where: { $0.id == tabId })?.cwd) else { return }
        let hub = channels
        let writer = terminals.cmdHistWriter
        Task {
            await writer.record(
                project: project, entries,
                list: { project in
                    guard case .success(let reply) = await hub.call("ccm:cmdhist-list", [.string(project)]) else { return nil }
                    return CmdHistRules.parse(reply, mask: { $0 })
                },
                add: { project, e in
                    let body: JSONValue = .object(["cmd": .string(e.command), "code": .number(Double(e.code)), "ms": .number(Double(e.ms)), "at": .number(Double(e.at))])
                    _ = await hub.call("ccm:cmdhist-add", [.string(project), body])
                }
            )
        }
    }

    func insertHistory(tabId: String, _ cmd: String) {
        if terminals.insertCommand(cmd, tabId: tabId) == .firstLine {
            showToast(ToastItem(.history, title: L.s("term.hist.multiline"), seconds: 4))
        }
    }

    func cmdHistModel(for tabId: String) -> CmdHistModel {
        let cwd = workspace.layout.allTabs.first(where: { $0.id == tabId })?.cwd
        let hub = channels
        return CmdHistModel(cwd: cwd, mask: { NotificationText.mask($0) }, fetch: { project in
            await hub.call("ccm:cmdhist-list", [.string(project)])
        })
    }
}
