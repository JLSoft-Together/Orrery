import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class GitM2bSceneTests: XCTestCase {
    func testCheckpointDialog() async {
        let channels = FakeChannels([
            "ccm:cp-state": .object([
                "ok": .bool(true), "root": .string("/w/orrery"), "on": .bool(true),
                "list": .array([
                    .object(["id": .string("a1"), "at": .number((Date().timeIntervalSince1970 - 120) * 1000), "label": .string("after@t:Fix the rail fold")]),
                    .object(["id": .string("b1"), "at": .number((Date().timeIntervalSince1970 - 300) * 1000), "label": .string("before@t:Fix the rail fold")]),
                ]),
            ]),
            "ccm:cp-diff": .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("src/rail/fold.rs"), "status": .string("M"), "added": .number(12), "removed": .number(3)]),
                .object(["path": .string("src/rail/tests.rs"), "status": .string("A"), "added": .number(40), "removed": .number(0)]),
            ])]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-checkpoints", width: 1000, height: 620, themes: [.orreryLight, .orreryDark])) { _, _ in
            let changes = ChangesModel(repo: "/w/orrery", git: SampleGitSource(), defaults: SnapDefaults.make("m2b"), channels: channels)
            await changes.openCheckpoints()
            return CheckpointDialog(changes: changes)
        }
    }
}
