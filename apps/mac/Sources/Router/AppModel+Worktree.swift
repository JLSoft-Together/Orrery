import Foundation
import FeatureTerminal
import FeatureWorkspace

extension AppModel {
    func openCheckTerminal(_ path: String, title: String, script: String, done: @escaping @MainActor (Int32?) -> Void) {
        page = .workspace
        let id = workspace.layout.openShell(title: title, cwd: path)
        terminals.runCheck(id, script: script, done: done)
    }

    func openSetupTerminal(_ path: String, title: String, script: String) {
        page = .workspace
        let id = workspace.layout.openShell(title: title, cwd: path)
        terminals.runOnStart(id, script: script)
    }
}
