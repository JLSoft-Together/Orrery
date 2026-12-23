import XCTest
import OrreryBridge
@testable import FeatureNotify

@MainActor
final class HeldWaitingTests: XCTestCase {
    private let t0 = Date(timeIntervalSince1970: 10_000)

    private func inputs(_ statuses: [(String, SessionStatus)]) -> [NotifyInput] {
        statuses.map { id, status in
            let t = TerminalSession(id: id, title: "T \(id)", cwd: "/p", status: status, waitingFor: status == .waiting ? "input needed" : nil)
            return NotifyInput(session: SessionRef(id: id), project: "/p", terminal: t)
        }
    }

    private func notifier(window: TimeInterval = 60, poster: RecordingPoster = RecordingPoster()) -> Notifier {
        Notifier(poster: poster, policy: NotifyPolicy(perProject: 1, window: window), groupEnabled: { false })
    }

    private func twoWaiting(_ n: Notifier, at: Date) {
        n.observe(inputs([("a", .working), ("b", .working)]), now: at)
        XCTAssertEqual(n.observe(inputs([("a", .waiting), ("b", .working)]), now: at).map(\.id), ["session:local/a"])
        XCTAssertEqual(n.observe(inputs([("a", .waiting), ("b", .waiting)]), now: at).map(\.id), [])
    }

    func testAHeldWaitingSessionIsToldOnceTheWindowOpens() {
        let n = notifier()
        twoWaiting(n, at: t0)
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(30)).map(\.id), [])
        let late = n.releaseHeld(now: t0.addingTimeInterval(61))
        XCTAssertEqual(late.map(\.id), ["session:local/b"])
        XCTAssertFalse(late.first?.body.contains("\n") ?? true)
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(200)).map(\.id), [])
    }

    func testAHeldSessionThatStoppedWaitingIsDropped() {
        let n = notifier()
        twoWaiting(n, at: t0)
        n.observe(inputs([("a", .waiting), ("b", .working)]), now: t0.addingTimeInterval(2))
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(61)).map(\.id), [])
    }

    func testReleasedSessionsStayWithinTheLimit() {
        let n = notifier()
        let ids = ["a", "b", "c"]
        n.observe(inputs(ids.map { ($0, .working) }), now: t0)
        XCTAssertEqual(n.observe(inputs(ids.map { ($0, .waiting) }), now: t0).count, 1)
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(61)).map(\.id), ["session:local/b"])
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(90)).map(\.id), [])
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(122)).map(\.id), ["session:local/c"])
    }

    func testNothingIsReleasedWhileTheAppIsInFront() {
        let n = notifier()
        twoWaiting(n, at: t0)
        n.appActive = { true }
        XCTAssertEqual(n.releaseHeld(now: t0.addingTimeInterval(61)).map(\.id), [])
    }

    func testTheReleaseRunsByItselfWithoutAnotherSnapshot() async throws {
        let poster = RecordingPoster()
        let n = notifier(window: 0.2, poster: poster)
        twoWaiting(n, at: Date())
        var posted: [String] = []
        for _ in 0..<200 where posted.count < 2 {
            try await Task.sleep(for: .milliseconds(10))
            await n.flush()
            posted = await poster.posted.map(\.id)
        }
        XCTAssertEqual(posted, ["session:local/a", "session:local/b"])
    }
}
