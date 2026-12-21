import Foundation
import OrreryBridge
import OrreryUI
import FeatureTerminal
import FeatureWorkspace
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
        let registry = terminals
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
            await registry.existingFreqModel(tabId)?.load()
        }
    }

    @discardableResult
    func insertHistory(tabId: String, _ cmd: String) -> Bool {
        switch terminals.insertCommand(cmd, tabId: tabId) {
        case .full: return true
        case .firstLine:
            showToast(ToastItem(.history, title: L.s("term.hist.multiline"), seconds: 4))
            return true
        case .notShell: cmdToast("term.hist.insert.notShell")
        case .busy: cmdToast("term.hist.insert.busy")
        case .unavailable: break
        }
        return false
    }

    func runHistory(tabId: String, _ cmd: String) -> TerminalRegistry.CommandRun {
        let result = terminals.runCommand(cmd, tabId: tabId)
        switch result {
        case .ran, .unavailable, .multiline: break
        case .notShell: cmdToast("term.hist.run.blockedNotShell")
        case .busy: cmdToast("term.hist.run.blockedBusy")
        case .noIntegration: cmdToast("term.hist.run.noIntegration")
        }
        return result
    }

    func cmdToast(_ key: String) {
        showToast(ToastItem(.history, title: L.s(key), seconds: 4))
    }

    func cmdHistModel(for tabId: String) -> CmdHistModel {
        let cwd = workspace.layout.allTabs.first(where: { $0.id == tabId })?.cwd
        let hub = channels
        let writer = terminals.cmdHistWriter
        let registry = terminals
        return CmdHistModel(
            cwd: cwd, mask: { NotificationText.mask($0) },
            remove: { project, entry in
                let body: JSONValue = .object(["cmd": .string(entry.raw), "at": .number(Double(entry.at))])
                guard case .success = await hub.call("ccm:cmdhist-remove", [.string(project), body]) else { return false }
                await writer.forget(project: project, at: entry.at)
                await registry.existingFreqModel(tabId)?.load()
                return true
            },
            fetch: { project in await hub.call("ccm:cmdhist-list", [.string(project)]) }
        )
    }

    var freqCommandsShown: Bool {
        let value = defaults.object(forKey: "ccm.freqCmds.show")
        if let b = value as? Bool { return b }
        if let s = value as? String { return s != "0" }
        return true
    }

    func freqBarVisible(_ tab: PaneTab) -> Bool {
        _ = marksRevision
        return freqCommandsShown && terminals.isShellPane(tab.id) && !terminals.isShellRunning(tab.id) && CmdHistRules.project(tab.cwd) != nil
    }

    func freqModel(for tab: PaneTab) -> FreqCommandsModel {
        let hub = channels
        let store = defaults
        return terminals.freqModel(for: tab.id) {
            FreqCommandsModel(
                cwd: tab.cwd, mask: { NotificationText.mask($0) },
                read: { store.string(forKey: FreqRules.storeKey) ?? store.string(forKey: FreqRules.legacyKey) },
                write: { store.set($0, forKey: FreqRules.storeKey) },
                fetch: { project in await hub.call("ccm:cmdhist-list", [.string(project)]) }
            )
        }
    }

    func insertFreq(tabId: String, _ cmd: String) {
        insertHistory(tabId: tabId, cmd)
    }
}
