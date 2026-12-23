import XCTest
import OrreryBridge
@testable import FeatureNotify

@MainActor
final class AdoptNotifyTests: XCTestCase {
    private func event(_ kind: NotifyKind, machine: String = MachineInfo.localId, external: Bool = true) -> NotifyEvent {
        NotifyEvent(session: SessionRef(machine: machine, id: "t1"), project: "/w", title: "Fix", kind: kind, external: external)
    }

    func testOnlyALocalExternalWaitingNoticeOffersOpenInOrrery() {
        let waiting = OutgoingNotification.make(event(.waiting), coalesced: 0)
        XCTAssertTrue(waiting.adopt)
        XCTAssertFalse(waiting.reply)
        let paned = OutgoingNotification.make(event(.waiting, external: false), coalesced: 0)
        XCTAssertFalse(paned.adopt)
        XCTAssertTrue(paned.reply)
        XCTAssertFalse(OutgoingNotification.make(event(.security), coalesced: 0).adopt)
        XCTAssertFalse(OutgoingNotification.make(event(.done), coalesced: 0).adopt)
        XCTAssertFalse(OutgoingNotification.make(event(.waiting, machine: "peer"), coalesced: 0).adopt)
    }

    func testTrackerCarriesTheExternalFlag() {
        var tracker = NotifyTracker()
        var t = SampleData.snapshot().terminals[0]
        t.status = .working
        let ref = SessionRef(id: t.id)
        _ = tracker.events([NotifyInput(session: ref, project: "p", terminal: t, external: true)])
        t.status = .waiting
        XCTAssertEqual(tracker.events([NotifyInput(session: ref, project: "p", terminal: t, external: true)]).map(\.external), [true])
    }
}
