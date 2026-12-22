import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class GitM3SceneTests: XCTestCase {
    func testPullRequestDialog() async {
        let channels = FakeChannels([
            "ccm:gh-pr": .object(["ok": .bool(true), "pr": .object([
                "number": .number(42), "title": .string("Add worktree tools to the mac app"), "url": .string("https://github.com/o/orrery/pull/42"),
                "state": .string("open"), "draft": .bool(false), "head": .string("feat/worktrees"), "headSha": .string("9f1c2ab4"), "base": .string("main"), "mergeable": .bool(true),
            ])]),
            "ccm:gh-ci": .object(["ok": .bool(true), "state": .string("failure"), "sha": .string("9f1c2ab4"), "runs": .array([
                .object(["name": .string("build (macos)"), "state": .string("success"), "url": .string("https://github.com/o/orrery/actions/runs/1"), "jobId": .number(1)]),
                .object(["name": .string("test (windows)"), "state": .string("failure"), "url": .string("https://github.com/o/orrery/actions/runs/2"), "jobId": .number(2)]),
            ])]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-pr", width: 1000, height: 640, themes: [.orreryLight, .orreryDark])) { _, _ in
            let remote = RemoteModel(channels: channels)
            remote.setRepo(root: "/w/orrery", branch: "feat/worktrees")
            for _ in 0..<400 where remote.ci.value == nil { try? await Task.sleep(for: .milliseconds(5)) }
            remote.tab = .pr
            return RemoteDialog(model: remote)
        }
    }

    func testWorktreeDialog() async {
        let row: (String, Bool, Bool, [String]) -> JSONValue = { name, clean, eligible, reasons in
            .object([
                "root": .string("/w/orrery"), "path": .string("/w/orrery-wt/" + name), "branch": .string(name), "base": .string("main"),
                "clean": .bool(clean), "eligible": .bool(eligible), "reasons": .array(reasons.map { .string($0) }),
            ])
        }
        let channels = FakeChannels([
            "ccm:wt-sweep": .object(["ok": .bool(true), "repos": .array([.object(["root": .string("/w/orrery"), "worktrees": .array([
                row("done", true, true, []), row("search", false, false, ["notMerged", "dirty"]),
            ])])])]),
            "ccm:wt-compare": .object(["ok": .bool(true), "base": .string("main"), "ahead": .number(2), "behind": .number(1), "files": .number(4), "merged": .bool(false)]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-worktrees", width: 1000, height: 640, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = WorktreeModel(channels: channels, git: SampleGitSource())
            model.sessions = { [WorktreeSession(id: "t", cwd: "/w/orrery-wt/search", title: "Improve search", status: .working)] }
            model.setRepo("/w/orrery")
            await model.show()
            return WorktreeDialog(model: model)
        }
    }
}
