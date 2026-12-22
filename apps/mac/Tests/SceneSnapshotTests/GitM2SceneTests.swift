import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit
@testable import FeatureFiles

@MainActor
final class GitM2SceneTests: XCTestCase {
    func testPushDialog() async {
        let core = CoreRepo(channels: FakeChannels(), cwd: "/w/orrery")
        await SceneHarness.run(SceneSpec(id: "git-push", width: 900, height: 620, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = GitPushModel(core: core)
            var form = PushForm(root: "/w/orrery", reference: "refs/heads/feat/native-ui")
            form.remote = "origin"
            form.branch = "feat/native-ui"
            form.loading = false
            form.setUpstream = true
            form.preview = PushPreview(
                head: "1a2b3c4d5e6f", local: "feat/native-ui", remotes: ["origin"], remote: "origin", branch: "feat/native-ui",
                hasUpstream: false, exists: false,
                commits: [PushCommit(hash: "1a2b3c4d5e6f", subject: "feat(mac): push with a preview"), PushCommit(hash: "9f8e7d6c5b4a", subject: "fix rail fold")],
                more: false
            )
            model.form = form
            return GitPushDialog(model: model)
        }
    }

    func testFileHistory() async {
        await SceneHarness.run(SceneSpec(id: "files-history", width: 1000, height: 480, themes: [.orreryLight, .orreryDark])) { _, _ in
            let root = WorkspaceSceneTests.repo
            let model = FilesModel(root: root, source: SampleFileSource(), desk: EditorDesk(hub: ChannelHub()))
            await model.start()
            await model.open(root + "/src/fold.rs")
            var state = HistoryState(path: root + "/src/fold.rs")
            state.loading = false
            state.versions = [FileVersion(id: "2", time: 1_700_000_000_000, size: 812), FileVersion(id: "1", time: 1_699_990_000_000, size: 640)]
            state.picked = "2"
            state.text = "old"
            state.current = EditorDiskView(kind: "text", text: "new", size: 3, mtimeMs: 1)
            state.compare = .ready(FileRules.draftDiff(disk: "fn fold() {\n    open();\n}\n", draft: "fn fold() {\n    close();\n}\n"))
            model.history = state
            return FilesView(model: model)
        }
    }
}
