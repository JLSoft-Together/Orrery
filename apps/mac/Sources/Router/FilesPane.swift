import SwiftUI
import OrreryUI
import FeatureFiles
import FeatureRun
import FeatureWorkspace

struct FilesPane: View {
    let app: AppModel
    let tab: PaneTab

    var body: some View {
        let root = tab.cwd ?? ""
        let items = root.isEmpty ? [] : app.run.problems.items(under: root)
        VStack(spacing: 0) {
            if !items.isEmpty {
                ProblemBar(items: items, root: root, limit: 3, open: { app.openProblem($0, line: $1, root: root) }) { app.run.clearProblems(under: root) }
                    .padding(Space.md)
            }
            FilesView(model: app.filesModel(for: tab))
        }
    }
}
