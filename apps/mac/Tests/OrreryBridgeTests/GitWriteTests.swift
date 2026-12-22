import XCTest
@testable import OrreryBridge

final class GitWriteTests: XCTestCase {
    let sample = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-a\n+A\n b\n@@ -10,1 +10,2 @@\n z\n+y\n"

    func testStatusTracksStagedAndUnstagedSides() {
        let out = GitParse.status(porcelainZ: "MM both.rs\0M  idx.rs\0 M wt.rs\0?? new.rs\0")
        XCTAssertEqual(out.map(\.stageState), [.partial, .staged, .unstaged, .unstaged])
    }

    func testPatchSplitsHunksWithHeader() {
        let p = DiffPatch.parse(sample)
        XCTAssertTrue(p.canApply)
        XCTAssertEqual(p.hunks.count, 2)
        XCTAssertEqual(p.patch(hunk: 1), "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -10,1 +10,2 @@\n z\n+y\n")
        XCTAssertNil(p.patch(hunk: 2))
        XCTAssertEqual(p.preview(hunk: 0), ["-a", "+A", " b"])
        let rows = DiffParse.rows(sample)
        XCTAssertEqual(rows.filter { $0.kind == .hunk }.map(\.hunk), [0, 1])
        XCTAssertEqual(rows.last?.hunk, 1)
    }

    func testRefNameValidation() {
        for ok in ["feat/notes", "fix-1", "release/2.0", "wip_x"] { XCTAssertTrue(GitRefName.isValid(ok), ok) }
        for bad in ["", "-x", "a..b", "a b", "x.lock", "a/", "/a", "a//b", "x~1", "a:b", "HEAD", ".hidden", "a/.b", "x@{1}"] {
            XCTAssertFalse(GitRefName.isValid(bad), bad)
        }
        XCTAssertEqual(GitRefName.worktreePath(repo: "/w/orrery", branch: "feat/notes"), "/w/orrery-wt/feat-notes")
    }

    func testBranchAndCommitParsing() {
        XCTAssertEqual(GitParse.branches("*main\n feat/x\n"), [GitBranch(name: "main", current: true), GitBranch(name: "feat/x")])
        XCTAssertEqual(GitParse.commitSummary("[main 1a2b3c4] Add notes\n 1 file changed"), "1a2b3c4 Add notes")
    }

    func testWriteArgsAreSeparateFromReadCommands() {
        let writes = [
            ProcessGitSource.stageArgs(["a"]), ProcessGitSource.unstageArgs(["a"]), ProcessGitSource.unstageFallbackArgs(["a"]),
            ProcessGitSource.applyArgs(.stage), ProcessGitSource.applyArgs(.unstage), ProcessGitSource.applyArgs(.discard),
            ProcessGitSource.discardArgs(GitFileChange(path: "a", kind: .modified)), ProcessGitSource.discardArgs(GitFileChange(path: "b", kind: .untracked)),
            ProcessGitSource.commitArgs("m"), ProcessGitSource.switchArgs("main"),
            ProcessGitSource.worktreeAddArgs(path: "/p", branch: "b", existing: false),
        ]
        for w in writes { XCTAssertTrue(ProcessGitSource.writeCommands.contains(w[0]), w.joined(separator: " ")) }
        let reads = [ProcessGitSource.statusArgs, ProcessGitSource.branchArgs, ProcessGitSource.diffArgs(GitFileChange(path: "a", kind: .modified), side: .staged)]
        for r in reads { XCTAssertTrue(ProcessGitSource.readCommands.contains(r[0])) }
        XCTAssertTrue(ProcessGitSource.readCommands.isDisjoint(with: ProcessGitSource.writeCommands.subtracting(["worktree"])))
        XCTAssertEqual(ProcessGitSource.stageArgs(["-rf"]), ["add", "--", "-rf"])
        XCTAssertEqual(ProcessGitSource.applyArgs(.unstage).prefix(3), ["apply", "--cached", "--reverse"])
    }

    func testWritesOnTempRepo() async throws {
        let git = "/usr/bin/git"
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-gw-\(UUID().uuidString)").path
        let dir = root + "/repo"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(atPath: root) }
        func sh(_ args: [String]) throws {
            _ = try ProcessGitSource.execute(git, ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=t"] + args, timeout: 10, cap: 1 << 16)
        }
        try sh(["init", "-q", "-b", "main"])
        try sh(["config", "user.email", "t@t"])
        try sh(["config", "user.name", "t"])
        let body = (1...30).map { "line \($0)" }.joined(separator: "\n") + "\n"
        try body.write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        try sh(["add", "a.txt"])
        try sh(["commit", "-q", "-m", "init"])
        let edited = body.replacingOccurrences(of: "line 2\n", with: "LINE 2\n").replacingOccurrences(of: "line 28\n", with: "LINE 28\n")
        try edited.write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        let src = ProcessGitSource(trash: { try FileManager.default.moveItem(atPath: $0.path, toPath: root + "/trashed-" + $0.lastPathComponent) })
        var status = try await src.status(repo: dir)
        let unstaged = DiffPatch.parse(try await src.diff(repo: dir, change: status[0], side: .unstaged))
        XCTAssertEqual(unstaged.hunks.count, 2)
        try await src.apply(repo: dir, patch: unstaged.patch(hunk: 0)!, action: .stage)
        status = try await src.status(repo: dir)
        XCTAssertEqual(status[0].stageState, .partial)
        let staged = DiffPatch.parse(try await src.diff(repo: dir, change: status[0], side: .staged))
        XCTAssertEqual(staged.hunks.count, 1)
        try await src.apply(repo: dir, patch: staged.patch(hunk: 0)!, action: .unstage)
        let s1 = try await src.status(repo: dir)
        XCTAssertEqual(s1[0].stageState, .unstaged)
        try await src.stage(repo: dir, paths: ["a.txt"])
        let s2 = try await src.status(repo: dir)
        XCTAssertEqual(s2[0].stageState, .staged)
        let summary = try await src.commit(repo: dir, message: "Edit lines")
        XCTAssertTrue(summary.hasSuffix("Edit lines"), summary)
        try "x\n".write(toFile: dir + "/b.txt", atomically: true, encoding: .utf8)
        let b = try await src.status(repo: dir).first { $0.path == "b.txt" }!
        try await src.discard(repo: dir, change: b)
        XCTAssertFalse(FileManager.default.fileExists(atPath: dir + "/b.txt"))
        let wt = root + "/repo-wt/feat-notes"
        try await src.addWorktree(repo: dir, path: wt, branch: "feat/notes")
        XCTAssertTrue(FileManager.default.fileExists(atPath: wt + "/a.txt"))
        let branches = try await src.branches(repo: dir)
        XCTAssertEqual(branches.first { $0.current }?.name, "main")
        XCTAssertTrue(branches.contains { $0.name == "feat/notes" })
        try sh(["branch", "other"])
        try await src.switchBranch(repo: dir, name: "other")
        let b2 = try await src.branches(repo: dir)
        XCTAssertEqual(b2.first { $0.current }?.name, "other")
        do {
            try await src.switchBranch(repo: dir, name: "--orphan")
            XCTFail("invalid name accepted")
        } catch let e as GitError {
            XCTAssertEqual(e, .invalidName)
        }
        do {
            try await src.switchBranch(repo: dir, name: "missing")
            XCTFail("missing branch accepted")
        } catch let e as GitError {
            XCTAssertNotNil(e.detail)
        }
    }
}
