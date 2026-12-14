@preconcurrency import OrreryFFI
import S6Kit
import XCTest

@MainActor
final class StreamTests: XCTestCase {
    private func fastConfig(rate: UInt32, coalesceMs: UInt32 = 2) -> PumpConfig {
        var c = defaultConfig()
        c.eventsPerSec = rate
        c.coalesceMs = coalesceMs
        c.heavyThreshold = UInt32.max
        return c
    }

    private func waitUntil(_ seconds: Double, _ cond: @MainActor () -> Bool) async {
        let end = Clock.ns() + UInt64(seconds * 1e9)
        while !cond() && Clock.ns() < end {
            try? await Task.sleep(nanoseconds: 2_000_000)
        }
    }

    func testOrderKeptThroughAsyncStream() async throws {
        let runner = try StreamRunner(config: fastConfig(rate: 2000))
        runner.keepRevs = true
        try runner.start()
        await waitUntil(10) { runner.appliedRevs.count >= 500 }
        await runner.stop()
        let revs = runner.appliedRevs
        XCTAssertGreaterThanOrEqual(revs.count, 500)
        XCTAssertEqual(revs.first, 1)
        var broken = 0
        for i in 1..<revs.count where revs[i] != revs[i - 1] + 1 { broken += 1 }
        XCTAssertEqual(broken, 0)
        XCTAssertEqual(runner.store.gaps, 0)
        XCTAssertEqual(runner.store.rowCount, 300)
        XCTAssertEqual(runner.store.agentCount, 50)
        XCTAssertEqual(runner.store.order.count, 300)
        XCTAssertFalse(runner.vm.observerAttached())
    }

    func testCancelConsumerReleasesEverything() async throws {
        weak var weakBridge: FrameBridge?
        weak var weakStore: MonitorStore?
        weak var weakRunner: StreamRunner?
        do {
            let runner = try StreamRunner(config: fastConfig(rate: 500))
            weakBridge = runner.bridge
            weakStore = runner.store
            weakRunner = runner
            try runner.start()
            await waitUntil(5) { runner.store.rev > 5 }
            runner.cancelConsumer()
            await runner.stop()
            XCTAssertFalse(runner.vm.observerAttached())
        }
        await waitUntil(2) { weakBridge == nil && weakStore == nil && weakRunner == nil }
        XCTAssertNil(weakRunner)
        XCTAssertNil(weakStore)
        XCTAssertNil(weakBridge)
    }

    func testOverflowTriggersResyncAndRecovers() async throws {
        var c = fastConfig(rate: 2000, coalesceMs: 1)
        c.terminals = 50
        c.agents = 10
        let runner = try StreamRunner(config: c)
        try runner.start()
        let block = Clock.ns() + 2_000_000_000
        while Clock.ns() < block {}
        await waitUntil(5) { runner.bridge.overflows > 0 && runner.bridge.pending < 5 }
        let revBefore = runner.store.rev
        await waitUntil(2) { runner.store.rev > revBefore + 5 }
        await runner.stop()
        XCTAssertGreaterThan(runner.bridge.overflows, 0)
        XCTAssertGreaterThan(runner.bridge.discarded, 0)
        XCTAssertGreaterThan(runner.vm.stats().resyncs, 0)
        XCTAssertGreaterThan(runner.store.rev, revBefore)
        XCTAssertEqual(runner.store.rowCount, 50)
    }

    func testPumpPanicIsCaughtAndStreamContinues() async throws {
        let runner = try StreamRunner(config: fastConfig(rate: 1000))
        try runner.start()
        await waitUntil(5) { runner.store.rev > 3 }
        runner.vm.injectPanic()
        await waitUntil(2) { runner.vm.stats().panicsCaught > 0 }
        let rev = runner.store.rev
        await waitUntil(5) { runner.store.rev > rev + 5 }
        await runner.stop()
        XCTAssertEqual(runner.vm.stats().panicsCaught, 1)
        XCTAssertGreaterThan(runner.store.rev, rev + 5)
        XCTAssertEqual(runner.store.rowCount, 300)
    }

    func testHiddenFlushesOncePerSecond() async throws {
        var c = fastConfig(rate: 200, coalesceMs: 16)
        c.hiddenFlushMs = 1000
        let runner = try StreamRunner(config: c)
        runner.vm.setVisible(visible: false)
        try runner.start()
        try await Task.sleep(nanoseconds: 3_200_000_000)
        await runner.stop()
        XCTAssertTrue((3...4).contains(runner.samples.count), "frames \(runner.samples.count)")
    }
}
