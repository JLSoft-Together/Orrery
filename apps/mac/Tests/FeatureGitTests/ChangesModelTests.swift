import XCTest
import OrreryBridge
@testable import FeatureGit

struct FailingGit: GitSource {
    let error: GitError
    func status(repo: String) async throws -> [GitFileChange] { throw error }
    func diff(repo: String, change: GitFileChange) async throws -> String { throw error }
    func worktrees(repo: String) async throws -> [GitWorktree] { throw error }
}

@MainActor
final class ChangesModelTests: XCTestCase {
    func testLoadsStatusAndFirstDiff() async {
        let m = ChangesModel(repo: "/w/orrery", git: SampleGitSource())
        XCTAssertEqual(m.phase, .loading)
        await m.load()
        XCTAssertEqual(m.phase, .ready)
        XCTAssertEqual(m.files.count, 4)
        XCTAssertEqual(m.selected, "src/rail/fold.rs")
        XCTAssertEqual(m.added, 9)
        XCTAssertEqual(m.removed, 3)
        XCTAssertTrue(m.rows.contains { $0.tone == .hunk })
        XCTAssertEqual(m.rows.first { $0.tone == .added }?.gutter2, "15")
        await m.select("docs/rail.md")
        XCTAssertEqual(m.selected, "docs/rail.md")
        await m.load()
        XCTAssertEqual(m.selected, "docs/rail.md")
    }

    func testFailureMapsToMessage() async {
        let m = ChangesModel(repo: "/tmp", git: FailingGit(error: .notRepository))
        await m.load()
        XCTAssertEqual(m.phase, .failed(.notRepository))
        XCTAssertEqual(LoadFailure.notRepository.messageKey, "load.failed.notRepository")
        let u = ChangesModel(repo: "/tmp", git: UnavailableGitSource())
        await u.load()
        XCTAssertEqual(u.phase, .failed(.unavailable))
    }

    func testChangeKindsHaveDistinctLettersAndTones() {
        let letters = GitChangeKind.allCases.map(\.letter)
        XCTAssertEqual(Set(letters).count, letters.count)
        XCTAssertEqual(ChangesModel.tone(.deleted), .status(.error))
    }
}
