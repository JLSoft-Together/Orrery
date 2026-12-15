import XCTest
import OrreryBridge
@testable import FeatureLaunch

final class FailingWorktreeGit: GitSource, @unchecked Sendable {
    var calls: [String] = []
    let error: GitError?

    init(error: GitError? = nil) {
        self.error = error
    }

    func status(repo: String) async throws -> [GitFileChange] { [] }
    func diff(repo: String, change: GitFileChange) async throws -> String { "" }
    func worktrees(repo: String) async throws -> [GitWorktree] { [] }
    func addWorktree(repo: String, path: String, branch: String) async throws {
        calls.append("\(repo)|\(path)|\(branch)")
        if let error { throw error }
    }
}

@MainActor
final class WorktreeLaunchTests: XCTestCase {
    func make(_ git: any GitSource) -> NewSessionModel {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let m = LaunchMachine(info: local, sessionCount: 1, projects: [LaunchProject(path: "/w/orrery", name: "orrery")])
        return NewSessionModel(machines: [m], defaults: UserDefaults(suiteName: "wt-\(UUID().uuidString)")!, git: git)
    }

    func testValidatesNameAndBuildsPath() {
        let m = make(FailingWorktreeGit())
        m.worktree = true
        XCTAssertFalse(m.canCreate)
        XCTAssertNil(m.worktreeProblem)
        m.worktreeName = "bad name"
        XCTAssertEqual(m.worktreeProblem, "launch.worktree.invalid")
        XCTAssertFalse(m.canCreate)
        m.worktreeName = "feat/notes"
        XCTAssertEqual(m.worktreePath, "/w/orrery-wt/feat-notes")
        XCTAssertTrue(m.canCreate)
        XCTAssertNil(m.request())
    }

    func testPrepareCreatesWorktreeOnlyWhenAsked() async {
        let git = FailingWorktreeGit()
        let m = make(git)
        let plain = await m.prepare()
        XCTAssertEqual(plain?.cwd, "/w/orrery")
        XCTAssertEqual(git.calls, [])
        m.worktree = true
        m.worktreeName = "feat/notes"
        let r = await m.prepare()
        XCTAssertEqual(r?.cwd, "/w/orrery-wt/feat-notes")
        XCTAssertEqual(git.calls, ["/w/orrery|/w/orrery-wt/feat-notes|feat/notes"])
    }

    func testPrepareShowsGitError() async {
        let m = make(FailingWorktreeGit(error: .rejected("fatal: 'feat/notes' is already checked out")))
        m.worktree = true
        m.worktreeName = "feat/notes"
        let r = await m.prepare()
        XCTAssertNil(r)
        XCTAssertEqual(m.error, "fatal: 'feat/notes' is already checked out")
        XCTAssertFalse(m.creating)
        m.worktreeName = "feat/other"
        XCTAssertNil(m.error)
    }
}
