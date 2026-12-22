import XCTest
import Synchronization
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

private final class SlowChannels: Channels, @unchecked Sendable {
    let gate = Mutex<[CheckedContinuation<Result<JSONValue, ChannelError>, Never>]>([])

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        await withCheckedContinuation { c in gate.withLock { $0.append(c) } }
    }

    var waiting: Int { gate.withLock { $0.count } }

    func answer(_ index: Int, _ value: JSONValue) {
        gate.withLock { $0[index] }.resume(returning: .success(value))
    }
}

@MainActor
final class ChangesDangerTests: XCTestCase {
    private let git = "/usr/bin/git"

    private func makeRepo() throws -> (root: String, dir: String) {
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-cd-\(UUID().uuidString)").resolvingSymlinksInPath().path
        let dir = root + "/repo"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(atPath: root + "/bin", withIntermediateDirectories: true)
        addTeardownBlock { try? FileManager.default.removeItem(atPath: root) }
        try sh(dir, ["init", "-q", "-b", "main"])
        try sh(dir, ["config", "user.email", "t@t"])
        try sh(dir, ["config", "user.name", "t"])
        try sh(dir, ["config", "commit.gpgsign", "false"])
        for name in ["work.txt", "staged.txt", "both.txt"] { try put(dir + "/" + name, "base\n") }
        try sh(dir, ["add", "."])
        try sh(dir, ["commit", "-q", "-m", "init"])
        try put(dir + "/work.txt", "unstaged edit\n")
        try put(dir + "/staged.txt", "staged edit\n")
        try put(dir + "/both.txt", "staged half\n")
        try put(dir + "/added.txt", "new staged\n")
        try sh(dir, ["add", "staged.txt", "both.txt", "added.txt"])
        try put(dir + "/both.txt", "unstaged half\n")
        try put(dir + "/loose.txt", "untracked\n")
        return (root, dir)
    }

    private func sh(_ dir: String, _ args: [String]) throws {
        _ = try ProcessGitSource.execute(git, ["-C", dir] + args, timeout: 10, cap: 1 << 16)
    }

    private func put(_ path: String, _ text: String) throws { try text.write(toFile: path, atomically: true, encoding: .utf8) }
    private func text(_ path: String) -> String? { try? String(contentsOfFile: path, encoding: .utf8) }

    private func model(_ root: String, _ dir: String) async -> ChangesModel {
        let bin = root + "/bin"
        let source = ProcessGitSource(trash: { url in
            try FileManager.default.moveItem(atPath: url.path, toPath: bin + "/" + url.lastPathComponent)
        })
        let m = ChangesModel(repo: dir, git: source, defaults: UserDefaults(suiteName: "danger-\(UUID().uuidString)")!)
        await m.load()
        return m
    }

    func testDiscardAllDropsOnlyUnstagedWorkAndTrashesUntracked() async throws {
        let (root, dir) = try makeRepo()
        let m = await model(root, dir)
        await m.requestDiscardAll(staged: false)
        guard case .discardAll(let plan) = m.confirm else { return XCTFail("no confirm") }
        XCTAssertEqual(Set(plan.changes.map(\.path)), ["work.txt", "both.txt", "loose.txt"])
        XCTAssertEqual(plan.trashed, 1)
        XCTAssertEqual(text(dir + "/work.txt"), "unstaged edit\n")
        await m.confirmPending()
        XCTAssertNil(m.note)
        XCTAssertEqual(text(dir + "/work.txt"), "base\n")
        XCTAssertEqual(text(dir + "/both.txt"), "staged half\n")
        XCTAssertEqual(text(dir + "/staged.txt"), "staged edit\n")
        XCTAssertEqual(text(dir + "/added.txt"), "new staged\n")
        XCTAssertNil(text(dir + "/loose.txt"))
        XCTAssertEqual(text(root + "/bin/loose.txt"), "untracked\n")
    }

    func testDiscardStagedKeepsUnstagedWork() async throws {
        let (root, dir) = try makeRepo()
        let m = await model(root, dir)
        await m.requestDiscardAll(staged: true)
        await m.confirmPending()
        XCTAssertNil(m.note)
        XCTAssertEqual(text(dir + "/staged.txt"), "base\n")
        XCTAssertEqual(text(dir + "/both.txt"), "unstaged half\n")
        XCTAssertNil(text(dir + "/added.txt"))
        XCTAssertEqual(text(root + "/bin/added.txt"), "new staged\n")
        XCTAssertEqual(text(root + "/bin/staged.txt"), "staged edit\n")
        XCTAssertEqual(text(dir + "/work.txt"), "unstaged edit\n")
        XCTAssertEqual(text(dir + "/loose.txt"), "untracked\n")
        XCTAssertEqual(m.stagedCount, 0)
    }

    func testDiscardStagedNeverOverwritesAFileThatIsStillOnDisk() async throws {
        let (root, dir) = try makeRepo()
        for name in ["kept.txt", "gone.txt", "old.txt"] { try put(dir + "/" + name, "base of \(name) with enough text to match a rename\n") }
        try sh(dir, ["add", "kept.txt", "gone.txt", "old.txt"])
        try sh(dir, ["commit", "-q", "-m", "more"])
        try sh(dir, ["rm", "-q", "--cached", "kept.txt"])
        try put(dir + "/kept.txt", "mine\n")
        try sh(dir, ["rm", "-q", "gone.txt"])
        try sh(dir, ["mv", "old.txt", "new.txt"])
        try put(dir + "/old.txt", "written again\n")
        let m = await model(root, dir)
        await m.requestDiscardAll(staged: true)
        await m.confirmPending()
        XCTAssertNil(m.note)
        XCTAssertEqual(text(dir + "/kept.txt"), "mine\n")
        XCTAssertEqual(text(dir + "/old.txt"), "written again\n")
        XCTAssertEqual(text(dir + "/gone.txt"), "base of gone.txt with enough text to match a rename\n")
        XCTAssertNil(text(dir + "/new.txt"))
        XCTAssertEqual(m.stagedCount, 0)
    }

    func testAFileChangedAfterTheQuestionIsLeftAlone() async throws {
        let (root, dir) = try makeRepo()
        let m = await model(root, dir)
        await m.requestDiscardAll(staged: false)
        try put(dir + "/work.txt", "typed while the dialog was open\n")
        await m.confirmPending()
        XCTAssertEqual(text(dir + "/work.txt"), "typed while the dialog was open\n")
        XCTAssertEqual(m.note?.error, true)
        XCTAssertNil(text(dir + "/loose.txt"))
    }

    func testUnsavedTextInFilesBlocksDiscardSwitchAndStash() async throws {
        let (root, dir) = try makeRepo()
        try sh(dir, ["branch", "other"])
        let m = await model(root, dir)
        let open = dir + "/work.txt"
        let real = { (p: String) in URL(fileURLWithPath: p).resolvingSymlinksInPath().path }
        m.unsaved = { path in real(open) == real(path) || real(open).hasPrefix(real(path) + "/") }
        await m.requestDiscardAll(staged: false)
        await m.confirmPending()
        XCTAssertEqual(text(open), "unstaged edit\n")
        XCTAssertEqual(text(dir + "/loose.txt"), "untracked\n")
        XCTAssertEqual(m.note?.text, L.s("git.m2.unsaved"))
        m.requestDiscard("work.txt")
        await m.confirmPending()
        XCTAssertEqual(text(open), "unstaged edit\n")
        await m.requestSwitch("other")
        await m.confirmPending()
        XCTAssertEqual(m.currentBranch, "main")
        m.requestStash()
        await m.submitStash()
        XCTAssertEqual(text(open), "unstaged edit\n")
        m.requestDiscard("both.txt")
        await m.confirmPending()
        XCTAssertEqual(text(dir + "/both.txt"), "staged half\n")
    }

    func testAPushPreviewThatLandsAfterTheDialogMovedOnIsDropped() async throws {
        let slow = SlowChannels()
        let push = GitPushModel(core: CoreRepo(channels: slow, cwd: "/w/a"))
        let first = Task { await push.open(root: "/w/a", reference: "refs/heads/a") }
        while slow.waiting < 1 { await Task.yield() }
        let second = Task { await push.open(root: "/w/b", reference: "refs/heads/b") }
        while slow.waiting < 2 { await Task.yield() }
        func preview(_ local: String) -> JSONValue {
            .object(["ok": .bool(true), "local": .string(local), "remote": .string("origin"), "branch": .string(local), "remotes": .array([.string("origin")]), "commits": .array([])])
        }
        slow.answer(1, preview("b"))
        await second.value
        slow.answer(0, preview("a"))
        await first.value
        XCTAssertEqual(push.form?.root, "/w/b")
        XCTAssertEqual(push.form?.preview?.local, "b")
        XCTAssertEqual(push.form?.branch, "b")
    }

    func testASecretStopNeedsASecondClickAndOtherErrorsStayVisible() async throws {
        let fake = FakeChannels([
            "ccm:git-push-preview": .object([
                "ok": .bool(true), "head": .string("abc123"), "local": .string("a"), "remote": .string("origin"), "branch": .string("a"),
                "remotes": .array([.string("origin")]), "exists": .bool(false), "commits": .array([.object(["hash": .string("abc123"), "subject": .string("s")])]),
            ]),
            "ccm:git-push": .object(["ok": .bool(false), "error": .string("secrets"), "hits": .array([.object(["path": .string("k"), "line": .number(3), "kind": .string("aws")])])]),
        ])
        let push = GitPushModel(core: CoreRepo(channels: fake, cwd: "/w/a"))
        await push.open(root: "/w/a", reference: "refs/heads/a")
        await push.submit()
        XCTAssertEqual(push.form?.blocked?.spots, [SecretSpot(path: "k", line: 3, kind: "aws")])
        XCTAssertEqual(push.form?.canPush, false)
        await push.submit()
        XCTAssertEqual(fake.called("ccm:git-push"), 1)
        fake.set("ccm:git-push", .object(["ok": .bool(false), "error": .string("auth"), "detail": .string("no")]))
        await push.submitAnyway()
        XCTAssertEqual(push.form?.failure, CoreOpError("auth", "no"))
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:git-push" }?.1.first?["scan"]?.bool, false)
    }
}
