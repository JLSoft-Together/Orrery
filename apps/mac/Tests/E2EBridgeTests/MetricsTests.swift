import XCTest
@testable import E2EBridge

final class MetricsTests: XCTestCase {
    func testFrameStatsPercentiles() {
        let s = E2EFrameStats.compute((1...100).map(Double.init))
        XCTAssertEqual(s.n, 100)
        XCTAssertEqual(s.p50, 50)
        XCTAssertEqual(s.p95, 95)
        XCTAssertEqual(s.p99, 99)
        XCTAssertEqual(s.max, 100)
        XCTAssertEqual(E2EFrameStats.compute([]), E2EFrameStats())
        XCTAssertEqual(E2EFrameStats.compute([7]).p99, 7)
    }

    func testCpuPercent() {
        let samples = [(t: 0.0, cpu: 0.0), (t: 1.0, cpu: 0.5)]
        XCTAssertEqual(E2EProc.cpuPercent(samples: samples, now: (t: 2.0, cpu: 1.5), windowMs: 1000), 100, accuracy: 0.001)
        XCTAssertEqual(E2EProc.cpuPercent(samples: [], now: (t: 1, cpu: 1), windowMs: 1000), 0)
        XCTAssertEqual(E2EProc.cpuPercent(samples: samples, now: (t: 1.0, cpu: 0.5), windowMs: 1000), 50, accuracy: 0.001)
        XCTAssertEqual(E2EProc.cpuPercent(samples: samples, now: (t: 2.0, cpu: 0.1), windowMs: 5000), 5, accuracy: 0.001)
        XCTAssertEqual(E2EProc.cpuPercent(samples: samples, now: (t: 2.0, cpu: -1), windowMs: 5000), 0)
    }

    func testRealProcessSample() {
        let s = E2EProc.sample()
        XCTAssertGreaterThan(s.rssPrivate, 1_000_000)
        XCTAssertGreaterThan(s.cpuSeconds, 0)
        XCTAssertGreaterThan(s.threads, 0)
        XCTAssertGreaterThan(s.handles, 2)
    }

    func testFrameClockWindowAndThrottle() {
        let seen = EmitCounter()
        let clock = E2EFrameClock { _, _ in seen.bump() }
        for i in 0..<10 { clock.record(durationMs: Double(i + 1), at: 100 + Double(i) * 0.001) }
        clock.record(durationMs: 50, at: 200)
        XCTAssertEqual(seen.value, 2)
        XCTAssertEqual(clock.stats(windowMs: 1000, at: 200.5).n, 1)
        XCTAssertEqual(clock.stats(windowMs: 120_000, at: 200.5).n, 11)
        XCTAssertEqual(clock.stats(windowMs: 120_000, at: 200.5).max, 50)
    }

    func testDisplayLinkProducesFrames() async throws {
        let clock = E2EFrameClock()
        clock.start()
        defer { clock.stop() }
        try await Task.sleep(nanoseconds: 400_000_000)
        let n = clock.stats(windowMs: 5000).n
        if n == 0 { throw XCTSkip("no active display on this machine") }
        XCTAssertGreaterThan(n, 3)
    }

    func testMetricsReadShape() {
        let m = E2EMetrics(clock: E2EFrameClock(), probe: { E2EProcSample(rssPrivate: 42, cpuSeconds: 3, threads: 5, handles: 6) })
        let r = m.read(windowMs: 500)
        XCTAssertEqual(r["rssPrivate"], 42)
        XCTAssertEqual(r["threads"], 5)
        XCTAssertEqual(r["handles"], 6)
        XCTAssertNotNil(r["frames.p95"])
        XCTAssertNotNil(r["cpu"])
    }
}

final class EmitCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var n = 0
    func bump() { lock.lock(); n += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return n }
}
