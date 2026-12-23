import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class WorktreeTakeUndoSceneTests: XCTestCase {
    func testTakenFileOffersUndo() async {
        let channels = FakeChannels([
            "ccm:wt-diff": .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("src/rail/fold.rs"), "status": .string("M"), "added": .number(2), "removed": .number(1), "binary": .bool(false)]),
            ]), "truncated": .bool(false)]),
            "ccm:wt-file-diff": .object(["ok": .bool(true), "text": .string("@@ -1 +1 @@\n-old\n+new\n"), "tooLarge": .bool(false)]),
            "ccm:wt-take": .object(["ok": .bool(true), "undo": .string("t1"), "undoDeletes": .bool(true)]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-worktree-take-undo", width: 900, height: 520, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = WorktreeCrossModel(repo: "/r", channels: channels, git: SampleGitSource())
            await model.start()
            if let file = model.files.value?.files.first { await model.select(file) }
            await model.take()
            return WorktreeCrossView(model: model).padding(Space.md)
        }
    }

    func testCheckpointWorktreeHunks() async {
        let channels = FakeChannels([
            "ccm:cp-state": .object([
                "ok": .bool(true), "root": .string("/w/orrery"), "on": .bool(true),
                "list": .array([.object(["id": .string("m1"), "at": .number((Date().timeIntervalSince1970 - 120) * 1000), "label": .string("manual")])]),
            ]),
            "ccm:cp-diff": .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("src/rail/fold.rs"), "status": .string("M"), "added": .number(1), "removed": .number(1)]),
            ])]),
            "ccm:cp-file-diff": .object(["ok": .bool(true), "text": .string("--- a/src/rail/fold.rs\n+++ b/src/rail/fold.rs\n@@ -1 +1 @@\n-old\n+new\n"), "tooLarge": .bool(false), "hash": .string("h1")]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-checkpoint-worktree-hunks", width: 1000, height: 620, themes: [.orreryLight, .orreryDark])) { _, _ in
            let changes = ChangesModel(repo: "/w/orrery", git: SampleGitSource(), defaults: SnapDefaults.make("a4"), channels: channels)
            await changes.openCheckpoints()
            await changes.checkpoints?.openDiff("src/rail/fold.rs")
            return CheckpointDialog(changes: changes)
        }
    }
}
