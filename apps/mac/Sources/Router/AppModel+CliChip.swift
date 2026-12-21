import Foundation
import FeatureTerminal
import FeatureWorkspace
import OrreryUI

extension AppModel {
    @discardableResult
    func typeCliCommand(_ command: String) -> Bool {
        if let tab = workspace.focusedTab, tab.source == .shell {
            return reportCliInsert(terminals.insertCommand(command, tabId: tab.id))
        }
        newShell()
        guard let tabId = workspace.focusedTab?.id else { return false }
        Task { [weak self] in
            for _ in 0..<20 {
                guard let self else { return }
                let result = self.terminals.insertCommand(command, tabId: tabId)
                if result != .unavailable { _ = self.reportCliInsert(result); return }
                try? await Task.sleep(for: .milliseconds(100))
            }
            self?.cmdToast("cli.pop.noShell")
        }
        return true
    }

    private func reportCliInsert(_ result: TerminalRegistry.CommandInsert) -> Bool {
        switch result {
        case .full: return true
        case .firstLine:
            cmdToast("term.hist.multiline")
            return true
        case .notShell:
            cmdToast("term.hist.insert.notShell")
        case .busy:
            cmdToast("term.hist.insert.busy")
        case .unavailable:
            cmdToast("cli.pop.noShell")
        }
        return false
    }
}
