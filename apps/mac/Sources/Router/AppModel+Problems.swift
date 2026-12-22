import Foundation
import FeatureFiles
import FeatureWorkspace

extension AppModel {
    func openProblem(_ path: String, line: Int) {
        guard let root = run.cwd, !root.isEmpty else { return }
        page = .workspace
        openTool(.files, cwd: root)
        guard let tab = workspace.layout.allTabs.first(where: { $0.source == .files && $0.cwd == root }) else { return }
        let model = filesModel(for: tab)
        Task {
            await model.start()
            await model.open(path)
            model.reveal(path: path, line: line)
        }
    }
}
