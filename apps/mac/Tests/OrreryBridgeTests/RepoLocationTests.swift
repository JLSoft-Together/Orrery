import XCTest
@testable import OrreryBridge

enum WatchRepo {
    static func make() throws -> String {
        let dir = NSTemporaryDirectory() + "orrery-watch-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: dir + "/sub/deep", withIntermediateDirectories: true)
        try git(dir, "init", "-q", "-b", "main")
        try "one\n".write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        try git(dir, "add", ".")
        try git(dir, "commit", "-q", "-m", "first")
        return RepoLocation.real(dir) ?? dir
    }

    static func git(_ dir: String, _ args: String...) throws {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        p.arguments = ["git", "-C", dir, "-c", "user.name=T", "-c", "user.email=t@x.y"] + args
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        try p.run()
        p.waitUntilExit()
        XCTAssertEqual(p.terminationStatus, 0, "git \(args)")
    }
}

final class RepoLocationTests: XCTestCase {
    func testSubdirResolvesToTopLevel() throws {
        let dir = try WatchRepo.make()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let loc = try XCTUnwrap(RepoLocation.resolve(dir + "/sub/deep"))
        XCTAssertEqual(loc.top, dir)
        XCTAssertEqual(loc.gitDir, dir + "/.git")
        XCTAssertEqual(loc.commonDir, dir + "/.git")
        XCTAssertEqual(loc.watchPaths, [dir])
    }

    func testWorktreeResolvesRealGitDir() throws {
        let dir = try WatchRepo.make()
        let wt = dir + "-wt"
        defer {
            try? FileManager.default.removeItem(atPath: dir)
            try? FileManager.default.removeItem(atPath: wt)
        }
        try WatchRepo.git(dir, "worktree", "add", "-q", "-b", "feat", wt)
        let loc = try XCTUnwrap(RepoLocation.resolve(wt))
        XCTAssertEqual(loc.top, RepoLocation.real(wt))
        XCTAssertEqual(loc.gitDir, dir + "/.git/worktrees/" + (wt as NSString).lastPathComponent)
        XCTAssertEqual(loc.commonDir, dir + "/.git")
        XCTAssertEqual(loc.watchPaths, [loc.top, dir + "/.git"])
    }

    func testNonRepoHomeAndRootAreRejected() throws {
        let plain = NSTemporaryDirectory() + "orrery-plain-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: plain, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(atPath: plain) }
        XCTAssertNil(RepoLocation.resolve(plain))
        XCTAssertNil(RepoLocation.resolve("/"))
        XCTAssertNil(RepoLocation.resolve(""))
        XCTAssertNil(RepoLocation.resolve("/definitely/not/here"))
        let dir = try WatchRepo.make()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        XCTAssertNil(RepoLocation.resolve(dir + "/sub", home: dir))
    }
}

final class RepoWatchHubTests: XCTestCase {
    func wait(_ c: TickDebouncerTests.Counter, atLeast n: Int, seconds: Double = 6) async {
        let end = Date().addingTimeInterval(seconds)
        while c.value < n, Date() < end { try? await Task.sleep(for: .milliseconds(50)) }
    }

    func waitStreams(_ w: FSEventsRepoWatcher, _ n: Int, seconds: Double = 6) async {
        let end = Date().addingTimeInterval(seconds)
        while w.streamCount != n, Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
    }

    func testSubdirWatchSeesIndexAndSiblingFiles() async throws {
        let dir = try WatchRepo.make()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05)
        let handle = w.watch(root: dir + "/sub") { c.bump() }
        await waitStreams(w, 1)
        try await Task.sleep(for: .milliseconds(500))
        let base = c.value
        try "two\n".write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        await wait(c, atLeast: base + 1)
        XCTAssertGreaterThan(c.value, base)
        try await Task.sleep(for: .milliseconds(500))
        let beforeAdd = c.value
        try WatchRepo.git(dir, "add", "a.txt")
        await wait(c, atLeast: beforeAdd + 1)
        XCTAssertGreaterThan(c.value, beforeAdd)
        handle?.cancel()
        await waitStreams(w, 0)
        XCTAssertEqual(w.streamCount, 0)
    }

    func testWorktreeStageTicks() async throws {
        let dir = try WatchRepo.make()
        let wt = dir + "-wt"
        defer {
            try? FileManager.default.removeItem(atPath: dir)
            try? FileManager.default.removeItem(atPath: wt)
        }
        try WatchRepo.git(dir, "worktree", "add", "-q", "-b", "feat", wt)
        try "w\n".write(toFile: wt + "/w.txt", atomically: true, encoding: .utf8)
        let c = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05)
        let handle = w.watch(root: wt) { c.bump() }
        await waitStreams(w, 1)
        try await Task.sleep(for: .milliseconds(500))
        let base = c.value
        try WatchRepo.git(wt, "add", "w.txt")
        await wait(c, atLeast: base + 1)
        XCTAssertGreaterThan(c.value, base)
        handle?.cancel()
    }

    func testNonRepoNeverOpensStream() async throws {
        let plain = NSTemporaryDirectory() + "orrery-plain-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: plain, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(atPath: plain) }
        let c = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05)
        let handle = w.watch(root: plain) { c.bump() }
        try await Task.sleep(for: .milliseconds(600))
        try "x".write(toFile: plain + "/a.txt", atomically: true, encoding: .utf8)
        try await Task.sleep(for: .milliseconds(500))
        XCTAssertEqual(w.streamCount, 0)
        XCTAssertEqual(w.subscriberCount, 0)
        XCTAssertEqual(c.value, 0)
        handle?.cancel()
    }

    func testSameRepoSharesOneStream() async throws {
        let dir = try WatchRepo.make()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let a = TickDebouncerTests.Counter()
        let b = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05)
        let h1 = w.watch(root: dir) { a.bump() }
        let h2 = w.watch(root: dir + "/sub/deep") { b.bump() }
        await waitStreams(w, 1)
        let end = Date().addingTimeInterval(4)
        while w.subscriberCount < 2, Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
        XCTAssertEqual(w.streamCount, 1)
        XCTAssertEqual(w.subscriberCount, 2)
        try await Task.sleep(for: .milliseconds(400))
        try "z\n".write(toFile: dir + "/z.txt", atomically: true, encoding: .utf8)
        await wait(a, atLeast: 1)
        await wait(b, atLeast: 1)
        XCTAssertGreaterThanOrEqual(a.value, 1)
        XCTAssertGreaterThanOrEqual(b.value, 1)
        h1?.cancel()
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(w.streamCount, 1)
        h2?.cancel()
        await waitStreams(w, 0)
        XCTAssertEqual(w.streamCount, 0)
    }

    func testCancelBeforeResolveLeavesNothing() async throws {
        let dir = try WatchRepo.make()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let w = FSEventsRepoWatcher(debounce: 0.05, latency: 0.02)
        for i in 0..<40 {
            let h = w.watch(root: dir) {}
            if i % 2 == 0 { h?.cancel() } else { try "s\(i)".write(toFile: dir + "/s.txt", atomically: true, encoding: .utf8); h?.cancel() }
        }
        try await Task.sleep(for: .milliseconds(1500))
        XCTAssertEqual(w.streamCount, 0)
        XCTAssertEqual(w.subscriberCount, 0)
    }

    func testDeletedRootStopsStreamAndFiresOnce() async throws {
        let dir = try WatchRepo.make()
        let c = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05)
        let handle = w.watch(root: dir) { c.bump() }
        await waitStreams(w, 1)
        try await Task.sleep(for: .milliseconds(400))
        try FileManager.default.removeItem(atPath: dir)
        await waitStreams(w, 0, seconds: 8)
        XCTAssertEqual(w.streamCount, 0)
        XCTAssertGreaterThanOrEqual(c.value, 1)
        handle?.cancel()
    }
}
