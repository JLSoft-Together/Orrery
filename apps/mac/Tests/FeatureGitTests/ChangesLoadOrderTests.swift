import XCTest
import OrreryBridge
@testable import FeatureGit

final class GatedGit: GitSource, @unchecked Sendable {
    private let lock = NSLock()
    private var held = false
    private let base = SampleGitSource()
    var numstatValue: [String: GitNumstat] = [:]
    var numstatDelayMs = 0
    var statusFails = false

    func hold() { lock.lock(); held = true; lock.unlock() }
    func release() { lock.lock(); held = false; lock.unlock() }
    private var isHeld: Bool { lock.lock(); defer { lock.unlock() }; return held }

    func status(repo: String) async throws -> [GitFileChange] {
        if statusFails { throw GitError.notRepository }
        return try await base.status(repo: repo)
    }

    func diff(repo: String, change: GitFileChange) async throws -> String {
        while isHeld { try await Task.sleep(for: .milliseconds(5)) }
        return try await base.diff(repo: repo, change: change)
    }

    func worktrees(repo: String) async throws -> [GitWorktree] { try await base.worktrees(repo: repo) }

    func numstat(repo: String) async throws -> [String: GitNumstat] {
        if numstatDelayMs > 0 { try await Task.sleep(for: .milliseconds(numstatDelayMs)) }
        return numstatValue
    }
}

@MainActor
final class ChangesLoadOrderTests: XCTestCase {
    func testStatsLandBeforeDiffFinishes() async {
        let g = GatedGit()
        g.numstatValue = ["x": GitNumstat(added: 1, removed: 2)]
        g.hold()
        let m = ChangesModel(repo: "/r", git: g)
        let t = Task { await m.load() }
        for _ in 0..<400 where m.stats.isEmpty { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertEqual(m.stats["x"], GitNumstat(added: 1, removed: 2))
        XCTAssertTrue(m.diffLoading)
        g.release()
        await t.value
        XCTAssertFalse(m.diffLoading)
    }

    func testFailedStatusCancelsNumstat() async {
        let g = GatedGit()
        g.statusFails = true
        g.numstatDelayMs = 40
        g.numstatValue = ["x": GitNumstat(added: 1, removed: 2)]
        let m = ChangesModel(repo: "/r", git: g)
        await m.load()
        try? await Task.sleep(for: .milliseconds(120))
        XCTAssertTrue(m.stats.isEmpty)
        XCTAssertEqual(m.phase, .failed(.notRepository))
    }

    func testNewerLoadWinsOverOlderNumstat() async {
        let g = GatedGit()
        g.numstatDelayMs = 60
        g.numstatValue = ["old": GitNumstat(added: 1, removed: 1)]
        let m = ChangesModel(repo: "/r", git: g)
        let first = Task { await m.load() }
        try? await Task.sleep(for: .milliseconds(10))
        g.numstatDelayMs = 0
        g.numstatValue = ["new": GitNumstat(added: 2, removed: 2)]
        await m.load()
        await first.value
        try? await Task.sleep(for: .milliseconds(120))
        XCTAssertEqual(Set(m.stats.keys), ["new"])
    }
}
