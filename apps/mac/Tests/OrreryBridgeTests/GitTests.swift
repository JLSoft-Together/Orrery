import XCTest
@testable import OrreryBridge

final class GitTests: XCTestCase {
    func testStatusPorcelainZ() {
        let raw = " M src/a.rs\0M  src/b.rs\0?? new file.txt\0R  docs/new.md\0docs/old.md\0UU conflict.rs\0 D gone.rs\0A  added.rs\0"
        let out = GitParse.status(porcelainZ: raw)
        XCTAssertEqual(out.map(\.kind), [.modified, .modified, .untracked, .renamed, .conflicted, .deleted, .added])
        XCTAssertEqual(out.map(\.staged), [false, true, false, true, true, false, true])
        XCTAssertEqual(out[2].path, "new file.txt")
        XCTAssertEqual(out[3].oldPath, "docs/old.md")
        XCTAssertEqual(out[3].path, "docs/new.md")
    }

    func testWorktreePorcelain() {
        let raw = "worktree /w/orrery\nHEAD abc\nbranch refs/heads/master\n\nworktree /w/orrery-wt/fix\nHEAD def\nbranch refs/heads/fix/keys\n\nworktree /w/orrery/.claude/worktrees/x\nHEAD 123\ndetached\n"
        let list = GitParse.worktrees(porcelain: raw)
        XCTAssertEqual(list.map(\.path), ["/w/orrery", "/w/orrery-wt/fix", "/w/orrery/.claude/worktrees/x"])
        XCTAssertEqual(list.map(\.branch), ["master", "fix/keys", nil])
        XCTAssertTrue(list[2].detached)
        let entries = WorktreeTable.entries(from: list)
        XCTAssertEqual(entries.map(\.main), Array(repeating: "/w/orrery", count: 3))
        XCTAssertEqual(entries.map(\.linked), [false, true, true])
    }

    func testWorktreeTableLookupPrefersDeepestPath() {
        var t = WorktreeTable()
        t.merge(WorktreeTable.entries(from: [GitWorktree(path: "/w/orrery"), GitWorktree(path: "/w/orrery/.claude/worktrees/x")]))
        XCTAssertEqual(t.lookup("/w/orrery/apps/mac")?.path, "/w/orrery")
        XCTAssertEqual(t.lookup("/w/orrery/.claude/worktrees/x/src")?.path, "/w/orrery/.claude/worktrees/x")
        XCTAssertEqual(t.lookup("/w/orrery/.claude/worktrees/x/src")?.linked, true)
        XCTAssertNil(t.lookup("/w/other"))
        XCTAssertNil(t.lookup("/w/orrery-old"))
        t.merge(WorktreeTable.entries(from: [GitWorktree(path: "/w/orrery")]))
        XCTAssertEqual(t.lookup("/w/orrery/.claude/worktrees/x/src")?.path, "/w/orrery")
    }

    func testDiffRows() {
        let rows = DiffParse.rows("diff --git a/x b/x\nindex 1..2\n--- a/x\n+++ b/x\n@@ -3,3 +3,4 @@ fn\n ctx\n-old\n+new\n+more\n \n\\ No newline at end of file\n")
        XCTAssertEqual(rows.map(\.kind), [.meta, .meta, .meta, .meta, .hunk, .context, .removed, .added, .added, .context, .note])
        XCTAssertEqual(rows[5].oldLine, 3)
        XCTAssertEqual(rows[6].oldLine, 4)
        XCTAssertEqual(rows[7].newLine, 4)
        XCTAssertEqual(rows[8].newLine, 5)
        XCTAssertEqual(rows[9].text, "")
        let c = DiffParse.counts(rows)
        XCTAssertEqual(c.added, 2)
        XCTAssertEqual(c.removed, 1)
    }

    func testOnlyReadOnlyGitCommands() {
        let all = [ProcessGitSource.statusArgs, ProcessGitSource.worktreeArgs,
                   ProcessGitSource.diffArgs(GitFileChange(path: "a", kind: .modified)),
                   ProcessGitSource.diffArgs(GitFileChange(path: "b", kind: .untracked))]
        XCTAssertEqual(all.map { $0[0] }, ["status", "worktree", "diff", "diff"])
        XCTAssertEqual(ProcessGitSource.worktreeArgs[1], "list")
        XCTAssertEqual(ProcessGitSource.topLevelArgs, ["rev-parse", "--show-toplevel"])
        XCTAssertEqual(ProcessGitSource.environment["GIT_OPTIONAL_LOCKS"], "0")
    }

    func testProcessGitSourceOnTempRepo() async throws {
        let git = "/usr/bin/git"
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-git-\(UUID().uuidString)").path
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(atPath: dir) }
        func sh(_ args: [String]) throws {
            _ = try ProcessGitSource.execute(git, ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=t"] + args, timeout: 10, cap: 1 << 16)
        }
        try sh(["init", "-q"])
        try "one\ntwo\n".write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        try sh(["add", "a.txt"])
        try sh(["commit", "-q", "-m", "init"])
        try "one\n2\n".write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        try "new\n".write(toFile: dir + "/b.txt", atomically: true, encoding: .utf8)
        let src = ProcessGitSource()
        let status = try await src.status(repo: dir)
        XCTAssertEqual(status.map(\.path), ["a.txt", "b.txt"])
        XCTAssertEqual(status.map(\.kind), [.modified, .untracked])
        let d1 = DiffParse.rows(try await src.diff(repo: dir, change: status[0]))
        XCTAssertEqual(DiffParse.counts(d1).added, 1)
        XCTAssertEqual(DiffParse.counts(d1).removed, 1)
        let d2 = DiffParse.rows(try await src.diff(repo: dir, change: status[1]))
        XCTAssertEqual(DiffParse.counts(d2).added, 1)
        try FileManager.default.createDirectory(atPath: dir + "/sub", withIntermediateDirectories: true)
        let fromSub = try await src.status(repo: dir + "/sub")
        XCTAssertEqual(fromSub.map(\.path), ["a.txt", "b.txt"])
        let subDiff = DiffParse.rows(try await src.diff(repo: dir + "/sub", change: fromSub[0]))
        XCTAssertEqual(DiffParse.counts(subDiff).added, 1)
        let wt = try await src.worktrees(repo: dir)
        XCTAssertEqual(wt.count, 1)
        do {
            _ = try await src.status(repo: FileManager.default.temporaryDirectory.path)
        } catch let e as GitError {
            XCTAssertEqual(e, .notRepository)
        }
    }

    func testLaunchCommandsAndSafety() {
        XCTAssertEqual(LaunchAgent.claude.command(model: LaunchModel("opus")), "claude --model opus")
        XCTAssertEqual(LaunchAgent.codex.command(model: LaunchModel("gpt-5")), "codex -m gpt-5")
        XCTAssertEqual(LaunchAgent.claude.command(model: .cliDefault), "claude")
        XCTAssertEqual(LaunchAgent.claude.command(model: LaunchModel("evil; rm")), "claude")
        XCTAssertNil(LaunchAgent.shell.command(model: nil))
        XCTAssertTrue(AgentCommand.isSafe(AgentCommand.codexReview))
        XCTAssertTrue(AgentCommand.isSafe("claude --model opus"))
        XCTAssertFalse(AgentCommand.isSafe("claude; rm -rf ~"))
        XCTAssertFalse(AgentCommand.isSafe("claude  --model"))
        XCTAssertFalse(AgentCommand.isSafe("codex $(id)"))
        XCTAssertFalse(AgentCommand.isSafe(""))
    }

    @MainActor
    func testWorktreeIndexQueriesOffMainOnce() async {
        let index = WorktreeIndex(git: SampleGitSource())
        index.ensure(["/Users/dev/work/orrery/src", "/Users/dev/work/orrery/src"])
        await index.waitIdle()
        XCTAssertEqual(index.table.lookup("/Users/dev/work/orrery-wt/fix-palette-keys/x")?.main, "/Users/dev/work/orrery")
        XCTAssertEqual(index.table.entries.count, 3)
    }
}
