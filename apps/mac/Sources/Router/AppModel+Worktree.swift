import Foundation
import FeatureTerminal
import FeatureWorkspace

extension AppModel {
    func openSetupTerminal(_ path: String, title: String, script: String) {
        page = .workspace
        let id = workspace.layout.openShell(title: title, cwd: path)
        terminals.runOnStart(id, script: script)
    }
}
