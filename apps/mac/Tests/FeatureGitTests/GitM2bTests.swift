import XCTest
import Synchronization
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

private final class GatedChannels: Channels, @unchecked Sendable {
    typealias Waiting = (channel: String, args: [JSONValue], resume: CheckedContinuation<Result<JSONValue, ChannelError>, Never>)
    private let state = Mutex<(replies: [String: JSONValue], held: Set<String>, waiting: [Waiting], log: [(String, [JSONValue])])>(([:], [], [], []))

    init(_ replies: [String: JSONValue], held: Set<String> = []) {
        state.withLock {
            $0.replies = replies
            $0.held = held
        }
    }

    func set(_ channel: String, _ reply: JSONValue) { state.withLock { $0.replies[channel] = reply } }

    func args(_ channel: String) -> [[JSONValue]] { state.withLock { s in s.log.filter { $0.0 == channel }.map(\.1) } }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                s.log.append((channel, args))
                if s.held.contains(channel) {
                    s.waiting.append((channel, args, c))
                    return nil
                }
                return s.replies[channel] ?? .null
            }
            if let now { c.resume(returning: .success(now)) }
        }
    }

    func answer(_ match: @Sendable ([JSONValue]) -> Bool, _ value: JSONValue) async {
        for _ in 0..<2000 {
            let found = state.withLock { s -> Waiting? in
                s.waiting.firstIndex { match($0.args) }.map { s.waiting.remove(at: $0) }
            }
            if let found {
                found.resume.resume(returning: .success(value))
                return
            }
            try? await Task.sleep(for: .milliseconds(5))
        }
        XCTFail("no matching request")
    }
}

@MainActor
final class GitM2bTests: XCTestCase {
    private let cpState: JSONValue = .object([
        "ok": .bool(true), "root": .string("/r"), "on": .bool(true),
        "list": .array([
            .object(["id": .string("a1"), "at": .number(2000), "label": .string("after@t:demo")]),
            .object(["id": .string("b1"), "at": .number(1000), "label": .string("before@t:demo")]),
        ]),
    ])

    private func files(_ path: String) -> JSONValue {
        .object(["ok": .bool(true), "files": .array([.object(["path": .string(path), "status": .string("M"), "added": .number(1), "removed": .number(1)])])])
    }

    func testLabelsAndTurnPairsFollowTheCore() {
        XCTAssertEqual(CheckpointLabel.parse("after@a%3Ab:fix: it"), CheckpointLabel(kind: "after", title: "fix: it", terminalId: "a:b"))
        XCTAssertEqual(CheckpointLabel.parse("before:old"), CheckpointLabel(kind: "before", title: "old", terminalId: nil))
        XCTAssertEqual(CheckpointLabel.parse("manual"), CheckpointLabel(kind: "manual", title: "", terminalId: nil))
        let list = ["after:x", "manual", "before:x", "after:y", "after:z"].enumerated().map { Checkpoint(id: "\($0.offset)", at: 0, label: $0.element) }
        XCTAssertEqual(CheckpointPair.turn(list, id: "0")?.before.id, "2")
        XCTAssertEqual(CheckpointPair.turn(list, id: "2")?.after.id, "0")
        XCTAssertNil(CheckpointPair.turn(list, id: "1"))
        XCTAssertNil(CheckpointPair.turn(list, id: "3"))
    }

    func testLateFilesReplyForAnotherCheckpointIsDropped() async {
        let channels = GatedChannels(["ccm:cp-state": cpState], held: ["ccm:cp-diff"])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        let first = Task { await model.load() }
        for _ in 0..<2000 where model.picked != "a1" || channels.args("ccm:cp-diff").isEmpty { try? await Task.sleep(for: .milliseconds(5)) }
        let second = Task { await model.pick("b1") }
        await channels.answer({ $0.first?["id"]?.string == "b1" }, files("new.txt"))
        await second.value
        await channels.answer({ $0.first?["id"]?.string == "a1" }, files("old.txt"))
        await first.value
        XCTAssertEqual(model.picked, "b1")
        XCTAssertEqual(model.files.map(\.path), ["new.txt"])
    }

    func testLateFileDiffAfterSwitchingFileIsDropped() async {
        let channels = GatedChannels(["ccm:cp-state": cpState, "ccm:cp-diff": files("x")], held: ["ccm:cp-file-diff"])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.load()
        await model.setScope(.turn)
        let first = Task { await model.openDiff("one") }
        for _ in 0..<2000 where model.diff?.path != "one" || channels.args("ccm:cp-file-diff").isEmpty { try? await Task.sleep(for: .milliseconds(5)) }
        let second = Task { await model.openDiff("two") }
        let patch: (String) -> JSONValue = { .object(["ok": .bool(true), "text": .string("--- a/\($0)\n+++ b/\($0)\n@@ -1 +1 @@\n-a\n+\($0)\n"), "tooLarge": .bool(false)]) }
        await channels.answer({ $0.first?["path"]?.string == "two" }, patch("two"))
        await second.value
        await channels.answer({ $0.first?["path"]?.string == "one" }, patch("one"))
        await first.value
        XCTAssertEqual(model.diff?.path, "two")
        XCTAssertEqual(model.diff?.patch.hunks.first?.last, "+two")
    }

    private func live(_ hash: String) -> JSONValue {
        .object(["ok": .bool(true), "text": .string("--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n"), "tooLarge": .bool(false), "hash": .string(hash)])
    }

    private func liveModel(_ revert: JSONValue) async -> (CheckpointModel, GatedChannels) {
        let channels = GatedChannels(["ccm:cp-state": cpState, "ccm:cp-diff": files("x"), "ccm:cp-file-diff": live("h1"), "ccm:cp-revert-hunk": revert])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.load()
        await model.openDiff("x")
        return (model, channels)
    }

    func testWorktreeHunkRevertSendsTheHashAndReloads() async {
        let (model, channels) = await liveModel(.object(["ok": .bool(true)]))
        XCTAssertEqual(channels.args("ccm:cp-file-diff").first?.first?["to"]?.string, "worktree")
        XCTAssertEqual(channels.args("ccm:cp-file-diff").first?.first?["from"]?.string, "a1")
        XCTAssertEqual(model.diff?.hash, "h1")
        channels.set("ccm:cp-file-diff", live("h2"))
        await model.revertHunk(0)
        XCTAssertEqual(channels.args("ccm:cp-revert-hunk").first?.first?["expectHash"]?.string, "h1")
        XCTAssertEqual(model.diff?.hash, "h2")
        XCTAssertEqual(channels.args("ccm:cp-file-diff").count, 2)
        XCTAssertEqual(model.note?.text, L.s("git.m2b.cp.hunkReverted"))
    }

    func testChangedFileReloadsTheHunksAndSaysSo() async {
        let (model, channels) = await liveModel(.object(["ok": .bool(false), "error": .string("changed")]))
        channels.set("ccm:cp-file-diff", live("h2"))
        await model.revertHunk(0)
        XCTAssertEqual(model.note?.text, L.s("git.m2b.cp.hunkChanged"))
        XCTAssertEqual(model.note?.error, true)
        XCTAssertEqual(model.diff?.hash, "h2")
        XCTAssertFalse(model.busy)
    }

    func testWorktreeHunkWithoutAHashCannotBeReverted() async {
        let channels = GatedChannels(["ccm:cp-state": cpState, "ccm:cp-diff": files("x"), "ccm:cp-file-diff": .object(["ok": .bool(true), "text": .string("@@ -1 +1 @@\n-a\n+b\n")])])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.load()
        await model.openDiff("x")
        XCTAssertFalse(model.canRevert)
        await model.revertHunk(0)
        XCTAssertTrue(channels.args("ccm:cp-revert-hunk").isEmpty)
    }

    func testLateRevertReplyAfterLeavingTheHunksIsDropped() async {
        let channels = GatedChannels(["ccm:cp-state": cpState, "ccm:cp-diff": files("x"), "ccm:cp-file-diff": live("h1")], held: ["ccm:cp-revert-hunk"])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.load()
        await model.openDiff("x")
        let slow = Task { await model.revertHunk(0) }
        for _ in 0..<2000 where channels.args("ccm:cp-revert-hunk").isEmpty { try? await Task.sleep(for: .milliseconds(5)) }
        model.closeDiff()
        await channels.answer({ _ in true }, .object(["ok": .bool(false), "error": .string("changed")]))
        await slow.value
        XCTAssertNil(model.diff)
        XCTAssertNil(model.note)
        XCTAssertEqual(channels.args("ccm:cp-file-diff").count, 1)
    }

    func testFailuresKeepStateAndToggleNeedsAnAnswer() async {
        let channels = GatedChannels(["ccm:cp-state": .object(["ok": .bool(false), "error": .string("failed")])])
        let model = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.load()
        XCTAssertNotNil(model.error)
        XCTAssertNil(model.on)
        model.askToggle()
        XCTAssertFalse(model.askingToggle)
        channels.set("ccm:cp-state", cpState)
        channels.set("ccm:cp-diff", files("x"))
        await model.load()
        XCTAssertNil(model.error)
        await model.toggle()
        XCTAssertTrue(channels.args("ccm:cp-set").isEmpty)
        channels.set("ccm:cp-set", .bool(false))
        model.askToggle()
        await model.toggle()
        XCTAssertEqual(model.note?.text, L.s("git.m2b.cp.setFailed"))
        XCTAssertEqual(model.on, true)
    }

    func testPushAccountLoadsSavesAndKeepsTheOldChoiceOnFailure() async {
        let preview: JSONValue = .object([
            "ok": .bool(true), "head": .string("abc"), "local": .string("main"), "remote": .string("origin"), "branch": .string("main"),
            "remotes": .array([.string("origin")]), "hasUpstream": .bool(true), "exists": .bool(true),
            "commits": .array([.object(["hash": .string("abc"), "subject": .string("s")])]),
        ])
        let channels = GatedChannels([
            "ccm:git-push-preview": preview,
            "ccm:gh-repo-account": .object(["github": .bool(true), "owner": .string("o"), "repo": .string("r"), "choice": .string("auto"), "access": .string("read"), "account": .object(["id": .string("g1"), "login": .string("ann")])]),
            "ccm:gh-accounts": .object(["ok": .bool(true), "accounts": .array([.object(["id": .string("g1"), "login": .string("ann")])])]),
            "ccm:gh-repo-account-set": .bool(false),
        ])
        let model = GitPushModel(core: CoreRepo(channels: channels, cwd: "/r"))
        await model.open(root: "/r", reference: "refs/heads/main")
        await model.accountTask?.value
        XCTAssertEqual(model.form?.accounts?.choice, "auto")
        XCTAssertEqual(model.form?.accounts?.warning, L.f("git.m2b.push.noteRead", "ann", "o/r"))
        XCTAssertEqual(model.form?.canPush, true)
        await model.pickAccount("g1")
        XCTAssertEqual(model.form?.failure?.code, "account")
        XCTAssertEqual(model.form?.accounts?.choice, "auto")
        XCTAssertEqual(channels.args("ccm:gh-repo-account-set").first?.first?["choice"]?.string, "g1")
    }

    func testAmendFillsAnEmptyMessageAndTakesItBack() async throws {
        let git = "/usr/bin/git"
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-am-\(UUID().uuidString)").resolvingSymlinksInPath().path
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        addTeardownBlock { try? FileManager.default.removeItem(atPath: dir) }
        for args in [["init", "-q", "-b", "main"], ["-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "commit", "-q", "--allow-empty", "-m", "subject", "-m", "body"]] {
            _ = try ProcessGitSource.execute(git, ["-C", dir] + args, timeout: 10, cap: 1 << 12)
        }
        let model = ChangesModel(repo: dir, git: ProcessGitSource(), defaults: UserDefaults(suiteName: "am-\(UUID().uuidString)")!)
        model.canAmend = true
        await model.setAmend(true)
        XCTAssertEqual(model.commitMessage, "subject\n\nbody")
        await model.setAmend(false)
        XCTAssertEqual(model.commitMessage, "")
        model.commitMessage = "mine"
        await model.setAmend(true)
        XCTAssertEqual(model.commitMessage, "mine")
        await model.setAmend(false)
        XCTAssertEqual(model.commitMessage, "mine")
    }

    func testPictureRules() {
        XCTAssertTrue(PictureRules.applies("a/B.PNG"))
        XCTAssertFalse(PictureRules.applies("a.svg"))
        XCTAssertEqual(PictureRules.side(Data("version https://git-lfs.github.com/spec/v1\n".utf8)), .failed("git.m2b.image.err.lfs"))
        XCTAssertEqual(PictureRules.side(Data("nope".utf8)), .failed("git.m2b.image.err.unsupported"))
        XCTAssertEqual(PictureRules.old(.success(.object(["ok": .bool(false), "error": .string("missing")]))), .absent)
        XCTAssertEqual(PictureRules.old(.success(.object(["ok": .bool(false), "error": .string("too-large")]))), .failed("git.m2b.image.err.tooLarge"))
    }
}
