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
        let items = root.isEmpty ? [] : app.run.problemItems(under: root)
        VStack(spacing: 0) {
            if !items.isEmpty {
                ProblemBar(items: items, root: root, limit: 3, open: { app.openProblem($0, line: $1, root: root) }) { app.run.clearProblems(under: root) }
                    .padding(Space.md)
            }
            if !root.isEmpty, app.run.checks.shows(root) {
                CheckStrip(store: app.run.checks, root: root).padding(Space.md)
            }
            let files = app.filesModel(for: tab)
            HttpSidecar(model: files) { http in
                FilesView(model: files, headExtra: AnyView(HStack(spacing: Space.md) {
                    http
                    if !root.isEmpty { CheckButton(store: app.run.checks, root: root) }
                }))
            }
            .onChange(of: files.openPath) { _, path in app.followFile(tab.id, path) }
        }
    }
}
