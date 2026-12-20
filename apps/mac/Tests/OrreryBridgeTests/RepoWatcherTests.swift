import XCTest
@testable import OrreryBridge

final class RepoWatchFilterTests: XCTestCase {
    func testFiltersNoise() {
        let r = "/r"
        XCTAssertTrue(RepoWatchFilter.relevant("/r/src/a.rs", root: r))
        XCTAssertTrue(RepoWatchFilter.relevant("/r/.git/index", root: r))
        XCTAssertTrue(RepoWatchFilter.relevant("/r/.git/HEAD", root: r))
        XCTAssertTrue(RepoWatchFilter.relevant("/r/.git/refs/heads/main", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/.git/objects/ab/cd", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/.git/index.lock", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/.git/logs/HEAD", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/.git", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/apps/win/target/debug/x", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r/web/node_modules/a/b.js", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/other/a.rs", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/rx/a.rs", root: r))
        XCTAssertFalse(RepoWatchFilter.relevant("/r", root: r))
        XCTAssertTrue(RepoWatchFilter.relevant("/r/a.rs", root: "/r/"))
        for d in [".build", "Pods", ".venv", "venv", "__pycache__", ".dart_tool", ".swiftpm", ".cache", ".turbo", "coverage", "out"] {
            XCTAssertFalse(RepoWatchFilter.relevant("/r/\(d)/x", root: r), d)
        }
    }

    func testWorktreeLocationKeepsRealGitDir() {
        let loc = RepoLocation(top: "/wt", gitDir: "/main/.git/worktrees/wt", commonDir: "/main/.git")
        XCTAssertTrue(RepoWatchFilter.relevant("/wt/a.rs", in: loc))
        XCTAssertFalse(RepoWatchFilter.relevant("/wt/.git", in: loc))
        XCTAssertTrue(RepoWatchFilter.relevant("/main/.git/worktrees/wt/index", in: loc))
        XCTAssertTrue(RepoWatchFilter.relevant("/main/.git/worktrees/wt/HEAD", in: loc))
        XCTAssertFalse(RepoWatchFilter.relevant("/main/.git/worktrees/wt/index.lock", in: loc))
        XCTAssertTrue(RepoWatchFilter.relevant("/main/.git/refs/heads/x", in: loc))
        XCTAssertTrue(RepoWatchFilter.relevant("/main/.git/packed-refs", in: loc))
        XCTAssertFalse(RepoWatchFilter.relevant("/main/.git/worktrees/other/index", in: loc))
        XCTAssertFalse(RepoWatchFilter.relevant("/main/.git/HEAD", in: loc))
        XCTAssertFalse(RepoWatchFilter.relevant("/main/src/a.rs", in: loc))
        XCTAssertEqual(loc.watchPaths, ["/wt", "/main/.git"])
        XCTAssertEqual(RepoLocation(top: "/r", gitDir: "/r/.git", commonDir: "/r/.git").watchPaths, ["/r"])
    }
}

final class TickDebouncerTests: XCTestCase {
    final class Counter: @unchecked Sendable {
        private let lock = NSLock()
        private var n = 0
        func bump() { lock.withLock { n += 1 } }
        var value: Int { lock.withLock { n } }
    }

    func testBurstFiresOnce() async throws {
        let c = Counter()
        let d = TickDebouncer(delay: 0.1, maxDelay: 1, queue: DispatchQueue(label: "t1")) { c.bump() }
        for _ in 0..<20 { d.poke() }
        try await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(c.value, 1)
        d.poke()
        try await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(c.value, 2)
    }

    func testMaxDelayForcesFireDuringContinuousPokes() async throws {
        let c = Counter()
        let d = TickDebouncer(delay: 0.2, maxDelay: 0.3, queue: DispatchQueue(label: "t2")) { c.bump() }
        for _ in 0..<14 {
            d.poke()
            try await Task.sleep(for: .milliseconds(50))
        }
        XCTAssertGreaterThanOrEqual(c.value, 1)
        try await Task.sleep(for: .milliseconds(500))
    }

    func testCancelDropsPendingFire() async throws {
        let c = Counter()
        let d = TickDebouncer(delay: 0.15, maxDelay: 1, queue: DispatchQueue(label: "t3")) { c.bump() }
        d.poke()
        d.cancel()
        try await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(c.value, 0)
    }
}

final class FSEventsRepoWatcherTests: XCTestCase {
    func tempRepo() throws -> String {
        let dir = try WatchRepo.make()
        try FileManager.default.createDirectory(atPath: dir + "/.git/objects/ab", withIntermediateDirectories: true)
        return dir
    }

    func wait(_ c: TickDebouncerTests.Counter, atLeast n: Int, seconds: Double = 6) async {
        let end = Date().addingTimeInterval(seconds)
        while c.value < n, Date() < end { try? await Task.sleep(for: .milliseconds(50)) }
    }

    func testMissingRootReturnsNil() {
        XCTAssertNil(FSEventsRepoWatcher().watch(root: "/definitely/not/here") {})
    }

    func testWorkFileTicksAndObjectsDoNot() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let handle = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05).watch(root: dir) { c.bump() }
        XCTAssertNotNil(handle)
        try await Task.sleep(for: .milliseconds(1200))
        let base = c.value
        try "x".write(toFile: dir + "/.git/objects/ab/cd", atomically: true, encoding: .utf8)
        try await Task.sleep(for: .milliseconds(900))
        XCTAssertEqual(c.value, base)
        try "y".write(toFile: dir + "/a.txt", atomically: true, encoding: .utf8)
        await wait(c, atLeast: base + 1)
        XCTAssertGreaterThanOrEqual(c.value, base + 1)
        handle?.cancel()
        let after = c.value
        try "z".write(toFile: dir + "/b.txt", atomically: true, encoding: .utf8)
        try await Task.sleep(for: .milliseconds(800))
        XCTAssertEqual(c.value, after)
    }

    func testGitIndexChangeTicks() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let handle = FSEventsRepoWatcher(debounce: 0.1, latency: 0.05).watch(root: dir) { c.bump() }
        XCTAssertNotNil(handle)
        try await Task.sleep(for: .milliseconds(800))
        try "i".write(toFile: dir + "/.git/index", atomically: true, encoding: .utf8)
        await wait(c, atLeast: 1)
        XCTAssertGreaterThanOrEqual(c.value, 1)
        handle?.cancel()
    }

    final class Toggle: @unchecked Sendable {
        private let lock = NSLock()
        private var live = true
        var on: Bool {
            get { lock.withLock { live } }
            set { lock.withLock { live = newValue } }
        }
    }

    func testAttachFiresOnceWithoutAnyChange() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let handle = FSEventsRepoWatcher(debounce: 0.05, latency: 0.05).watch(root: dir) { c.bump() }
        await wait(c, atLeast: 1)
        XCTAssertEqual(c.value, 1)
        XCTAssertEqual(handle?.isActive, true)
        handle?.cancel()
    }

    func testResolveFailureMarksHandleInactive() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let w = FSEventsRepoWatcher(debounce: 0.05, latency: 0.05, resolve: { _ in nil })
        let handle = w.watch(root: dir) {}
        for _ in 0..<100 where handle?.isActive == true { try await Task.sleep(for: .milliseconds(20)) }
        XCTAssertEqual(handle?.isActive, false)
        XCTAssertEqual(w.streamCount, 0)
        XCTAssertEqual(w.subscriberCount, 0)
    }

    func testRootChangedReattachesAndKeepsWatching() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let w = FSEventsRepoWatcher(debounce: 0.05, latency: 0.05)
        let handle = w.watch(root: dir) { c.bump() }
        await wait(c, atLeast: 1)
        let top = try XCTUnwrap(RepoLocation.resolve(dir)).top
        w.hub.queue.async { w.hub.rootChanged(top) }
        await wait(c, atLeast: 2)
        XCTAssertGreaterThanOrEqual(c.value, 2)
        XCTAssertEqual(handle?.isActive, true)
        XCTAssertEqual(w.streamCount, 1)
        XCTAssertEqual(w.subscriberCount, 1)
        let base = c.value
        try "q".write(toFile: dir + "/q.txt", atomically: true, encoding: .utf8)
        await wait(c, atLeast: base + 1)
        XCTAssertGreaterThan(c.value, base)
        handle?.cancel()
    }

    func testRootChangedWithVanishedRootStopsAndSignals() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let c = TickDebouncerTests.Counter()
        let gate = Toggle()
        let w = FSEventsRepoWatcher(debounce: 0.05, latency: 0.05, resolve: { gate.on ? RepoLocation.resolve($0) : nil })
        let handle = w.watch(root: dir) { c.bump() }
        await wait(c, atLeast: 1)
        let top = try XCTUnwrap(RepoLocation.resolve(dir)).top
        gate.on = false
        w.hub.queue.async { w.hub.rootChanged(top) }
        await wait(c, atLeast: 2)
        XCTAssertGreaterThanOrEqual(c.value, 2)
        XCTAssertEqual(handle?.isActive, false)
        XCTAssertEqual(w.streamCount, 0)
        handle?.cancel()
    }

    func testStreamDeinitWithoutStopIsSafe() async throws {
        let dir = try tempRepo()
        defer { try? FileManager.default.removeItem(atPath: dir) }
        let hub = RepoWatchHub(debounce: 0.05, latency: 0.05, resolve: { RepoLocation.resolve($0) })
        let loc = try XCTUnwrap(RepoLocation.resolve(dir))
        var stream: RepoStream? = RepoStream(location: loc, hub: hub)
        XCTAssertTrue(stream?.start(queue: hub.queue, latency: 0.05) == true)
        stream = nil
        try "w".write(toFile: dir + "/w.txt", atomically: true, encoding: .utf8)
        try await Task.sleep(for: .milliseconds(300))
        let again = RepoStream(location: loc, hub: hub)
        again.stop()
        again.stop()
    }
}

final class RaceTimeoutTests: XCTestCase {
    func testFastOpWins() async {
        let v = await raceTimeout(.seconds(2), fallback: 0) { 7 }
        XCTAssertEqual(v, 7)
    }

    func testHangingOpFallsBackAfterLimit() async {
        let start = Date()
        let v = await raceTimeout(.milliseconds(150), fallback: -1) {
            try? await Task.sleep(for: .seconds(30))
            return 1
        }
        XCTAssertEqual(v, -1)
        XCTAssertLessThan(Date().timeIntervalSince(start), 3)
    }
}

final class GitKeepStateTests: XCTestCase {
    func testMergeAndRebaseStateFilesAreRelevant() {
        for n in ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REBASE_HEAD", "rebase-merge/head-name", "rebase-apply/next"] {
            XCTAssertTrue(RepoWatchFilter.relevant("/r/.git/" + n, root: "/r"), n)
        }
        XCTAssertFalse(RepoWatchFilter.relevant("/r/.git/MERGE_MSG.lock", root: "/r"))
    }
}
