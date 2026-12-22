import Foundation
import OrreryBridge
import FeatureRun
import FeatureTerminal

extension AppModel {
    var problemRoots: [String] {
        var out = Set(workspace.layout.allTabs.filter { $0.source == .files }.compactMap(\.cwd))
        if let root = run.cwd { out.insert(root) }
        out.remove("")
        return out.sorted()
    }

    func wireTermProblems() {
        let scan = terminals.problemScan
        scan.roots = { [weak self] in self?.problemRoots ?? [] }
        scan.publish = { [weak self] in self?.run.setTerminalProblems($0) }
        run.onClearProblems = { [weak scan] in scan?.dismiss(under: $0) }
    }
}
