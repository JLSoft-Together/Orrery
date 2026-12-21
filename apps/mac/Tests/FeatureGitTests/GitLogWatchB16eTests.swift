import XCTest
import OrreryBridge
@testable import FeatureGit

@MainActor
final class GitLogWatchB16eTests: XCTestCase {
    func waitFor(seconds: Double = 10, _ cond: @escaping @MainActor () -> Bool) async {
        let end = Date().addingTimeInterval(seconds)
        while !cond(), Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
    }

    func testTickAfterNewCommitReloadsRows() async throws {
        let repo = try LogRepo.make()
        defer { try? FileManager.default.removeItem(atPath: repo) }
        let w = ManualRepoWatcher()
        let m = GitLogModel(repo: repo, defaults: UserDefaults(suiteName: "logwatch16e.\(UUID().uuidString)")!, watcher: w)
        m.start()
        await waitFor { w.active == 1 && !m.rows.isEmpty }
        let before = m.rows.count
        XCTAssertGreaterThan(before, 0)
        try LogRepo.write(repo, "c.txt", "new\n")
        try LogRepo.git(repo, "add", ".")
        try LogRepo.git(repo, "commit", "-q", "-m", "fourth")
        w.fire()
        await waitFor { m.rows.count > before }
        XCTAssertEqual(m.rows.count, before + 1)
        XCTAssertEqual(m.rows.first?.subject, "fourth")
        m.stop()
    }

    func testTickWithoutMoveKeepsRows() async throws {
        let repo = try LogRepo.make()
        defer { try? FileManager.default.removeItem(atPath: repo) }
        let w = ManualRepoWatcher()
        let m = GitLogModel(repo: repo, defaults: UserDefaults(suiteName: "logwatch16e2.\(UUID().uuidString)")!, watcher: w)
        m.start()
        await waitFor { w.active == 1 && !m.rows.isEmpty }
        let before = m.rows.map(\.hash)
        w.fire()
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(m.rows.map(\.hash), before)
        m.stop()
    }
}
