import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class TurnReviewSceneTests: XCTestCase {
    func testTurnReview() async throws {
        let now = Date().timeIntervalSince1970 * 1000
        let channels = FakeChannels([
            "ccm:cp-state": .object(["ok": .bool(true), "root": .string("/w/orrery"), "on": .bool(true), "list": .array([
                .object(["id": .string("m1"), "at": .number(now - 120_000), "label": .string("manual")]),
                .object(["id": .string("a1"), "at": .number(now - 300_000), "label": .string("after@s1:Fix rail badge")]),
                .object(["id": .string("b1"), "at": .number(now - 900_000), "label": .string("before@s1:Fix rail badge")]),
            ])]),
            "ccm:cp-diff": .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("src/rail/mod.rs"), "status": .string("M"), "added": .number(18), "removed": .number(4)]),
                .object(["path": .string("src/rail/tests.rs"), "status": .string("A"), "added": .number(40), "removed": .number(0)]),
            ])]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-turn-review", width: 1000, height: 620, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/w/orrery"))
            model.prefer = "s1"
            await model.load()
            return TurnReviewDialog(model: model, name: "Fix rail badge", openChanges: {}, dismiss: {})
        }
    }
}
