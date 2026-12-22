import Foundation
import FeatureFiles
import FeatureRun
import FeatureWorkspace

extension AppModel {
    func openProblem(_ path: String, line: Int, root: String? = nil) {
        guard let root = root ?? run.cwd, !root.isEmpty, let safe = ProjectPath.inside(path, root: root) else { return }
        page = .workspace
        openTool(.files, cwd: root)
        guard let tab = workspace.layout.allTabs.first(where: { $0.source == .files && $0.cwd == root }) else { return }
        let model = filesModel(for: tab)
        Task {
            await model.start()
            await model.open(safe)
            model.reveal(path: safe, line: line)
        }
    }
}
