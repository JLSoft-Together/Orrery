import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

final class RecordingGit: GitSource, @unchecked Sendable {
    let inner = SampleGitSource()
    private let lock = NSLock()
    private var log: [String] = []

    var writes: [String] { lock.withLock { log } }
    private func record(_ s: String) { lock.withLock { log.append(s) } }

    func status(repo: String) async throws -> [GitFileChange] { try await inner.status(repo: repo) }
    func diff(repo: String, change: GitFileChange) async throws -> String { try await inner.diff(repo: repo, change: change) }
    func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String { try await inner.diff(repo: repo, change: change, side: side) }
    func worktrees(repo: String) async throws -> [GitWorktree] { try await inner.worktrees(repo: repo) }
    func branches(repo: String) async throws -> [GitBranch] { try await inner.branches(repo: repo) }
    func stage(repo: String, paths: [String]) async throws { record("stage \(paths.joined(separator: ","))"); try await inner.stage(repo: repo, paths: paths) }
    func unstage(repo: String, paths: [String]) async throws { record("unstage \(paths.joined(separator: ","))"); try await inner.unstage(repo: repo, paths: paths) }
    func apply(repo: String, patch: String, action: GitPatchAction) async throws { record("apply \(action.rawValue)") }
    func discard(repo: String, change: GitFileChange) async throws { record("discard \(change.path)"); try await inner.discard(repo: repo, change: change) }
    func commit(repo: String, message: String) async throws -> String { record("commit"); return try await inner.commit(repo: repo, message: message) }
    func switchBranch(repo: String, name: String) async throws { record("switch \(name)"); try await inner.switchBranch(repo: repo, name: name) }
    func addWorktree(repo: String, path: String, branch: String) async throws { record("worktree \(branch)") }
}

@MainActor
final class GitWriteFlowTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "git-\(UUID().uuidString)")! }

    func testReadingNeverWrites() async {
        let git = RecordingGit()
        let m = ChangesModel(repo: "/w/orrery", git: git, defaults: defaults())
        await m.load()
        await m.select("docs/rail.md")
        await m.show(.unstaged)
        await m.load()
        XCTAssertEqual(git.writes, [])
        XCTAssertEqual(m.currentBranch, "feat/native-ui")
        XCTAssertEqual(m.language, .markdown)
        await m.select("src/rail/fold.rs")
        XCTAssertEqual(m.language, .rust)
    }

    func testStageToggleAndCommit() async {
        let git = RecordingGit()
        let m = ChangesModel(repo: "/w/orrery", git: git, defaults: defaults())
        await m.load()
        await m.toggleStage("src/rail/fold.rs")
        XCTAssertEqual(git.writes, ["stage src/rail/fold.rs"])
        XCTAssertEqual(m.files.first { $0.path == "src/rail/fold.rs" }?.stageState, .staged)
        await m.toggleStage("docs/rail.md")
        XCTAssertEqual(git.writes.last, "unstage docs/rail.md,docs/sidebar.md")
        XCTAssertFalse(m.canCommit)
        await m.commit()
        XCTAssertFalse(git.writes.contains("commit"))
        m.commitMessage = "Fold returns state"
        XCTAssertTrue(m.canCommit)
        await m.commit()
        XCTAssertEqual(git.writes.last, "commit")
        XCTAssertEqual(m.commitMessage, "")
        XCTAssertEqual(m.note?.error, false)
    }

    func testDestructiveOpsNeedConfirm() async {
        let git = RecordingGit()
        let m = ChangesModel(repo: "/w/orrery", git: git, defaults: defaults())
        await m.load()
        m.requestDiscard("src/rail/fold.rs")
        XCTAssertEqual(git.writes, [])
        guard case .discardFile(let f) = m.confirm else { return XCTFail("no confirm") }
        XCTAssertEqual(f.path, "src/rail/fold.rs")
        m.cancelPending()
        XCTAssertNil(m.confirm)
        XCTAssertEqual(git.writes, [])
        m.requestDiscard("src/rail/fold.rs")
        await m.confirmPending()
        XCTAssertEqual(git.writes, ["discard src/rail/fold.rs"])

        await m.select("src/rail/prefs.rs")
        let hunkRow = m.rows.first { m.hunk(forRow: $0.id) != nil }
        XCTAssertNotNil(hunkRow)
        XCTAssertTrue(m.canApplyHunks)
        await m.hunkAction(0, .unstage)
        XCTAssertEqual(git.writes.last, "apply unstage")
        await m.select("src/rail/tree_cache.rs")
        XCTAssertFalse(m.canApplyHunks)
    }

    func testHunkDiscardAndSwitchConfirm() async {
        let git = RecordingGit()
        let m = ChangesModel(repo: "/w/orrery", git: git, defaults: defaults())
        await m.load()
        await m.hunkAction(0, .discard)
        guard case .discardHunk(_, 0, let preview) = m.confirm else { return XCTFail("no confirm") }
        XCTAssertFalse(preview.isEmpty)
        XCTAssertEqual(git.writes, [])
        await m.confirmPending()
        XCTAssertEqual(git.writes, ["apply discard"])
        await m.requestSwitch("master")
        XCTAssertEqual(m.confirm, .switchBranch("master"))
        await m.confirmPending()
        XCTAssertEqual(git.writes.last, "switch master")
        XCTAssertEqual(m.currentBranch, "master")
        await m.requestSwitch("master")
        XCTAssertNil(m.confirm)
    }

    func testCommentsSelectSavePromptAndSendOnlyOnClick() async {
        let d = defaults()
        let m = ChangesModel(repo: "/w/orrery", git: RecordingGit(), defaults: d)
        await m.load()
        let code = m.rows.filter { $0.tone == .added }.map(\.id)
        let c = m.comments
        c.select(code[0], extend: false)
        c.select(code[2], extend: true)
        XCTAssertEqual(c.selection, code[0]...code[2])
        XCTAssertFalse(c.save(path: "src/rail/fold.rs", rows: m.rows))
        c.draft = "Return bool"
        XCTAssertTrue(c.save(path: "src/rail/fold.rs", rows: m.rows))
        XCTAssertNil(c.selection)
        XCTAssertEqual(c.items.first?.location, "src/rail/fold.rs:15-17")
        XCTAssertEqual(c.items.first?.snippet.count, 3)
        XCTAssertTrue(c.prompt.contains("1. src/rail/fold.rs:15"))
        XCTAssertTrue(c.prompt.contains("(lines 15-17) Return bool"))
        XCTAssertTrue(c.prompt.contains("Return bool"))
        XCTAssertEqual(CommentsModel(repo: "/w/orrery", defaults: d).items.count, 1)

        let input = RecordingPaneInput(result: .pasted)
        let count0 = await input.count
        XCTAssertEqual(count0, 0)
        let target = CommentTarget(id: "tab:t1", title: "Claude", target: .tab("t1"))
        await c.send(to: target, input: input)
        let sent = await input.sent
        XCTAssertEqual(sent.count, 1)
        XCTAssertEqual(sent.first?.0, .tab("t1"))
        XCTAssertFalse(sent.first?.1.hasSuffix("\r") ?? true)
        XCTAssertEqual(c.note?.error, false)
        c.clearAll()
        await c.send(to: target, input: input)
        let after = await input.count
        XCTAssertEqual(after, 1)
    }

    func testPromptCapAndStaleReconcile() {
        let long = String(repeating: "x", count: 900)
        let many = (0..<20).map { DiffComment(path: "a.swift", startLine: $0, endLine: $0, snippet: [long], text: long) }
        let built = DiffCommentPrompt.build(many, repo: "/w/orrery")
        XCTAssertLessThanOrEqual(built.text.count, DiffCommentPrompt.maxChars)
        XCTAssertLessThan(built.included, 20)
        XCTAssertTrue(built.text.contains("more notes not included"))
        XCTAssertEqual(DiffCommentPrompt.snippet(Array(repeating: long, count: 9)).count, 4)
        XCTAssertEqual(DiffCommentPrompt.snippet([long]).first?.count, 200)
        let c = DiffComment(path: "a", startLine: 1, endLine: 2, snippet: ["let a", "let b"], text: "t")
        XCTAssertFalse(DiffCommentPrompt.reconcile(c, texts: ["x", "let a", "let b"]))
        XCTAssertTrue(DiffCommentPrompt.reconcile(c, texts: ["let a", "let c"]))
    }
}
