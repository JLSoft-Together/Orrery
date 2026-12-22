import Synchronization
import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

private final class Flag: @unchecked Sendable {
    private let value = Mutex(false)
    var isSet: Bool { value.withLock { $0 } }
    func set() { value.withLock { $0 = true } }
}

private final class Probe: @unchecked Sendable {
    let released: Flag
    init(_ released: Flag) { self.released = released }
    deinit { released.set() }
}

final class FrameBridgeTests: XCTestCase {
    private func frame(rev: UInt64, base: UInt64, full: Bool = false, header: HeaderDto? = nil, order: [String]? = nil) -> FrameDto {
        FrameDto(
            rev: rev, baseRev: base, full: full, stale: false, urgent: false, slices: 0, terminals: order ?? [], terminalsRemoved: [],
            terminalOrder: order, agents: [], agentsRemoved: [], links: [], linksRemoved: [], activityAppended: 0, header: header,
            rail: nil, tree: nil, statusBar: nil, inbox: nil, usage: nil, entities: nil, notify: nil
        )
    }

    private func header(needs: UInt32) -> HeaderDto {
        HeaderDto(needs: needs, running: 0, idle: 0, ended: 0, worst: nil, worstStale: false, risk: nil)
    }

    func testSequencerFirstFullThenDeltasInOrder() {
        var s = FrameSequencer()
        XCTAssertEqual(s.accept(rev: 5, baseRev: 0, full: true), .apply)
        XCTAssertEqual(s.accept(rev: 6, baseRev: 5, full: false), .apply)
        XCTAssertEqual(s.accept(rev: 7, baseRev: 6, full: false), .apply)
        XCTAssertEqual(s.rev, 7)
    }

    func testSequencerGapThenDropsUntilFull() {
        var s = FrameSequencer()
        XCTAssertEqual(s.accept(rev: 1, baseRev: 0, full: true), .apply)
        XCTAssertEqual(s.accept(rev: 5, baseRev: 3, full: false), .gap)
        XCTAssertEqual(s.accept(rev: 6, baseRev: 5, full: false), .drop)
        XCTAssertEqual(s.accept(rev: 9, baseRev: 0, full: true), .apply)
        XCTAssertEqual(s.accept(rev: 10, baseRev: 9, full: false), .apply)
    }

    func testSequencerNonFullFirstFrameIsGapAndDuplicateDrops() {
        var s = FrameSequencer()
        XCTAssertEqual(s.accept(rev: 3, baseRev: 2, full: false), .gap)
        XCTAssertEqual(s.accept(rev: 4, baseRev: 3, full: true), .apply)
        XCTAssertEqual(s.accept(rev: 4, baseRev: 3, full: false), .drop)
        XCTAssertEqual(s.accept(rev: 3, baseRev: 2, full: false), .drop)
    }

    func testFeedAppliesDeltaAndNeverRequestsResyncWhenInOrder() async {
        let feed = FfiVmFeed()
        let resyncs = Mutex(0)
        feed.setResync { resyncs.withLock { $0 += 1 } }
        var it = feed.frames().makeAsyncIterator()
        _ = await it.next()
        feed.onFrame(frame: frame(rev: 1, base: 0, full: true, header: header(needs: 1), order: ["a"]))
        var d = await it.next()
        XCTAssertEqual(d?.header?.needs, 1)
        XCTAssertEqual(d?.terminalOrder, ["a"])
        feed.onFrame(frame: frame(rev: 2, base: 1, header: header(needs: 4)))
        d = await it.next()
        XCTAssertEqual(d?.header?.needs, 4)
        XCTAssertEqual(d?.rev, 2)
        XCTAssertEqual(resyncs.withLock { $0 }, 0)
    }

    func testFeedResyncsOnceOnGapAndSkipsDeltasUntilFull() async {
        let feed = FfiVmFeed()
        let resyncs = Mutex(0)
        feed.setResync { resyncs.withLock { $0 += 1 } }
        let seen = Mutex<[UInt64]>([])
        let stream = feed.frames()
        let reader = Task {
            for await d in stream { seen.withLock { $0.append(d.rev) } }
        }
        feed.onFrame(frame: frame(rev: 1, base: 0, full: true, header: header(needs: 1)))
        feed.onFrame(frame: frame(rev: 5, base: 3, header: header(needs: 9)))
        feed.onFrame(frame: frame(rev: 6, base: 5, header: header(needs: 9)))
        XCTAssertEqual(resyncs.withLock { $0 }, 1)
        feed.onFrame(frame: frame(rev: 7, base: 0, full: true, header: header(needs: 2)))
        feed.onFrame(frame: frame(rev: 8, base: 7, header: header(needs: 3)))
        XCTAssertEqual(resyncs.withLock { $0 }, 1)
        try? await Task.sleep(for: .milliseconds(100))
        reader.cancel()
        let revs = seen.withLock { $0 }
        XCTAssertFalse(revs.contains(5))
        XCTAssertFalse(revs.contains(6))
        XCTAssertEqual(revs.last, 8)
    }

    func testCancelScopeCancelsTokenWhenTaskCancelled() async {
        let token = Mutex<CancelToken?>(nil)
        let started = Flag()
        let task = Task {
            await CancelScope.run { t in
                token.withLock { $0 = t }
                started.set()
                while !t.isCancelled() { try? await Task.sleep(for: .milliseconds(5)) }
            }
        }
        while !started.isSet { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertEqual(token.withLock { $0?.isCancelled() }, false)
        task.cancel()
        await task.value
        XCTAssertEqual(token.withLock { $0?.isCancelled() }, true)
    }

    func testCancelScopeDoesNotCancelOnNormalFinish() async {
        let token = Mutex<CancelToken?>(nil)
        let value = await CancelScope.run { t -> Int in
            token.withLock { $0 = t }
            return 7
        }
        XCTAssertEqual(value, 7)
        XCTAssertEqual(token.withLock { $0?.isCancelled() }, false)
    }

    func testViewObservationReleasesGuardWhenTaskCancelled() async {
        let released = Flag()
        let acquired = Flag()
        let task = Task {
            await ViewObservation.hold {
                acquired.set()
                return Probe(released)
            }
        }
        while !acquired.isSet { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertFalse(released.isSet)
        task.cancel()
        await task.value
        XCTAssertTrue(released.isSet)
    }
}
