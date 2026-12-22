import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit
@testable import FeatureRun

@MainActor
final class M12SceneTests: XCTestCase {
    private struct Ranges: GitRangeReading {
        func ranges(repo: String) async throws -> GitRangeLists? {
            let at = Date(timeIntervalSince1970: 1_790_000_000)
            return GitRangeLists(upstream: "origin/main", incoming: [
                GitRangeCommit(hash: "4be1a90c77", author: "Dana", time: at, subject: "Fix rail folding on restore"),
            ], outgoing: [
                GitRangeCommit(hash: "9f1c2ab4d0", author: "Sam", time: at, subject: "Add worktree setup panel"),
                GitRangeCommit(hash: "17ac02ffb3", author: "Sam", time: at, subject: "Keep the worktree when cleanup fails"),
            ])
        }

        func blob(repo: String, rev: String, path: String, cap: Int) async throws -> Data { Data() }
    }

    private let themes: [ThemeId] = [.orreryLight, .orreryDark]

    func testWorktreeCleanupOffer() async {
        let channels = FakeChannels([
            "ccm:wt-sweep": .object(["ok": .bool(true), "repos": .array([.object(["worktrees": .array([.object([
                "root": .string("/w/orrery"), "path": .string("/w/orrery-wt/search"), "branch": .string("search"), "clean": .bool(true), "eligible": .bool(true), "mergedInto": .string("main"),
            ])])])])]),
            "ccm:wt-compare": .object(["ok": .bool(true), "base": .string("main"), "ahead": .number(0), "behind": .number(1), "files": .number(0), "merged": .bool(true)]),
            "ccm:wt-cleanup": .object(["ok": .bool(true), "cleanup": .array([.string("docker compose down --volumes"), .string("rm -rf node_modules/.cache")])]),
        ])
        await SceneHarness.run(SceneSpec(id: "m12-worktree-cleanup", width: 1000, height: 640, themes: themes)) { _, _ in
            let model = WorktreeModel(channels: channels, git: SampleGitSource())
            model.setRepo("/w/orrery")
            await model.show()
            await model.remove(model.list[0])
            return WorktreeDialog(model: model)
        }
    }

    func testIncomingOutgoing() async {
        await SceneHarness.run(SceneSpec(id: "m12-git-range", width: 1000, height: 640, themes: themes)) { _, _ in
            let model = GitRangeModel(source: Ranges())
            await model.show(root: "/w/orrery")
            return GitRangeDialog(model: model) { _ in }
        }
    }

    func testReinstallOffer() async {
        let flow = InstallFlow(
            token: 1, targets: [InstallTarget(serial: "emulator-5554", name: "Pixel 8")], phase: .done, path: "/w/app-release.apk",
            package: "com.example.app", version: "2.1", size: 12_000_000,
            results: [.init(target: InstallTarget(serial: "emulator-5554", name: "Pixel 8"), error: "The installed app is signed with a different key.", code: "signature")]
        )
        await SceneHarness.run(SceneSpec(id: "m12-reinstall", width: 1000, height: 640, themes: themes)) { _, _ in
            DeviceInstallDialog(model: DevicesModel(hub: ChannelHub(channels: FakeChannels())), flow: flow)
        }
    }
}
