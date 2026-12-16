import XCTest
@testable import OrreryBridge

final class GitStashTests: XCTestCase {
    func testStashArgs() {
        XCTAssertEqual(ProcessGitSource.stashArgs("main 2026-12-17 10:05", untracked: false), ["stash", "push", "-m", "main 2026-12-17 10:05"])
        XCTAssertEqual(ProcessGitSource.stashArgs("x", untracked: true), ["stash", "push", "-u", "-m", "x"])
        XCTAssertEqual(ProcessGitSource.stashArgs("", untracked: false), ["stash", "push"])
        XCTAssertTrue(ProcessGitSource.writeCommands.contains("stash"))
    }

    func testStashLabelIsSingleLineAndCapped() {
        XCTAssertEqual(ProcessGitSource.stashLabel("  a\nb  "), "a b")
        XCTAssertEqual(ProcessGitSource.stashLabel(String(repeating: "z", count: 300)).count, 200)
    }

    func testStashDefaultsToUnavailable() async {
        struct Bare: GitSource {
            func status(repo: String) async throws -> [GitFileChange] { [] }
            func diff(repo: String, change: GitFileChange) async throws -> String { "" }
            func worktrees(repo: String) async throws -> [GitWorktree] { [] }
        }
        do {
            try await Bare().stash(repo: "/r", name: "n", includeUntracked: false)
            XCTFail("expected unavailable")
        } catch {
            XCTAssertEqual(error as? GitError, .unavailable)
        }
    }
}
