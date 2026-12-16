import XCTest
@testable import OrreryUI

@MainActor
final class FeedbackTests: XCTestCase {
    func testPhaseBoundaries() {
        XCTAssertEqual(Feedback.phase(0), .none)
        XCTAssertEqual(Feedback.phase(99), .none)
        XCTAssertEqual(Feedback.phase(100), .disableOnly)
        XCTAssertEqual(Feedback.phase(999), .disableOnly)
        XCTAssertEqual(Feedback.phase(1000), .spinner)
        XCTAssertEqual(Feedback.phase(3000), .spinner)
        XCTAssertEqual(Feedback.phase(3001), .stepLabel)
    }

    func testShownDefers200ms() {
        XCTAssertEqual(Feedback.shown(99), .none)
        XCTAssertEqual(Feedback.shown(100), .disableOnly)
        XCTAssertEqual(Feedback.shown(1199), .disableOnly)
        XCTAssertEqual(Feedback.shown(1200), .spinner)
        XCTAssertEqual(Feedback.shown(3200), .spinner)
        XCTAssertEqual(Feedback.shown(3201), .stepLabel)
        XCTAssertFalse(Feedback.shown(1199).hasIndicator)
    }

    func testShownNeverAheadOfPhase() {
        let rank: [FeedbackPhase: Int] = [.none: 0, .disableOnly: 1, .spinner: 2, .stepLabel: 3]
        for t in 0..<5000 { XCTAssertLessThanOrEqual(rank[Feedback.shown(t)]!, rank[Feedback.phase(t)]!, "\(t)") }
    }

    func testPhaseFlags() {
        XCTAssertFalse(FeedbackPhase.none.disablesInput)
        XCTAssertTrue(FeedbackPhase.disableOnly.disablesInput)
        XCTAssertFalse(FeedbackPhase.disableOnly.hasIndicator)
        XCTAssertTrue(FeedbackPhase.spinner.hasIndicator)
        XCTAssertTrue(FeedbackPhase.stepLabel.keepsWidth)
        XCTAssertFalse(FeedbackPhase.none.keepsWidth)
    }

    func testPendingTracksElapsed() {
        var p = FeedbackPending()
        XCTAssertEqual(p.phase(5000), .none)
        p.begin(10_000)
        p.begin(10_500)
        XCTAssertEqual(p.phase(10_050), .none)
        XCTAssertEqual(p.phase(10_100), .disableOnly)
        XCTAssertEqual(p.shown(11_100), .disableOnly)
        XCTAssertEqual(p.shown(11_200), .spinner)
        XCTAssertEqual(p.phase(13_001), .stepLabel)
        XCTAssertEqual(p.phase(9_000), .none)
        p.end()
        XCTAssertEqual(p.shown(13_500), .none)
        XCTAssertFalse(p.isActive)
    }

    func testPendingNextChange() {
        var p = FeedbackPending()
        XCTAssertNil(p.nextChangeMs(0))
        p.begin(1000)
        XCTAssertEqual(p.nextChangeMs(1000), 1100)
        XCTAssertEqual(p.nextChangeMs(1100), 2000)
        XCTAssertEqual(p.nextChangeMs(2000), 2200)
        XCTAssertEqual(p.nextChangeMs(2200), 4001)
        XCTAssertEqual(p.nextChangeMs(4001), 4201)
        XCTAssertNil(p.nextChangeMs(4201))
    }

    func testWaitFollowsClockAndTimer() async throws {
        var now = 0
        let wait = FeedbackWait(clock: { now })
        wait.begin()
        XCTAssertEqual(wait.shown, .none)
        XCTAssertTrue(wait.isBusy)
        now = 150
        try await Task.sleep(for: .milliseconds(250))
        XCTAssertEqual(wait.shown, .disableOnly)
        wait.end()
        XCTAssertEqual(wait.shown, .none)
        XCTAssertFalse(wait.isBusy)
    }

    func testDelayedFiresOnceAndCancels() async throws {
        var fired = 0
        KitTimer.delayed(.milliseconds(20)) { fired += 1 }
        let cancelled = KitTimer.delayed(.milliseconds(20)) { fired += 10 }
        cancelled.cancel()
        try await Task.sleep(for: .milliseconds(120))
        XCTAssertEqual(fired, 1)
    }

    func testEveryStopsWhenTickReturnsFalse() async throws {
        var ticks = 0
        KitTimer.every({ .milliseconds(10) }) {
            ticks += 1
            return ticks < 3
        }
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(ticks, 3)
    }
}
