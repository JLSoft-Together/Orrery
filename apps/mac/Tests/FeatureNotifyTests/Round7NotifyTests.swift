import XCTest
import OrreryBridge
@testable import FeatureNotify

final class Round7NotifyTests: XCTestCase {
    func testTrayListsWaitingOnlyOldestFirst() {
        var a = TerminalSession(id: "a", title: "A", cwd: "/p/one", status: .waiting)
        a.statusSince = "2026-12-15T02:00:00Z"
        var b = TerminalSession(id: "b", title: "B", cwd: "/p/two", status: .waiting)
        b.statusSince = "2026-12-15T01:00:00Z"
        let c = TerminalSession(id: "c", title: "C", cwd: "/p/three", status: .working)
        let info = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)
        let s = TraySummary.build([(info: info, state: MonitorState(snapshot: MonitorSnapshot(terminals: [a, b, c], agents: [])))])
        XCTAssertEqual(s.waiting.map(\.title), ["B", "A"])
        XCTAssertEqual(s.badge, "2")
        XCTAssertEqual(s.waiting.first?.project, "two")
    }

    func testAttentionGateBouncesOnRiseWhileInactive() {
        var g = AttentionGate()
        XCTAssertTrue(g.shouldBounce(waiting: 1, active: false))
        XCTAssertFalse(g.shouldBounce(waiting: 1, active: false))
        XCTAssertFalse(g.shouldBounce(waiting: 2, active: true))
        XCTAssertFalse(g.shouldBounce(waiting: 0, active: false))
    }

    func testReplyTextIsOneCleanLine() {
        XCTAssertEqual(NoticeReplyText.clean("  yes\r\nplease\u{7} "), "yes please")
        XCTAssertEqual(NoticeReplyText.clean("\n\n"), "")
        XCTAssertEqual(NoticeReplyText.clean(String(repeating: "a", count: 3000)).count, NoticeReplyText.maxLength)
    }

    func testWaitingNotificationOffersReplyOnlyLocal() {
        let e = NotifyEvent(session: SessionRef(id: "s"), project: "/p", title: "T", kind: .waiting)
        XCTAssertTrue(OutgoingNotification.make(e, coalesced: 0).reply)
        let remote = NotifyEvent(session: SessionRef(machine: "peer", id: "s"), project: "/p", title: "T", kind: .waiting)
        XCTAssertFalse(OutgoingNotification.make(remote, coalesced: 0).reply)
    }

    func testCoreNoticeCategoryStable() {
        let a = CoreNotice(tag: "x", title: "t", body: "b", actions: [(id: "1", label: "One")])
        let b = CoreNotice(tag: "y", title: "t2", body: "b2", actions: [(id: "1", label: "One")])
        XCTAssertEqual(a.category, b.category)
        XCTAssertEqual(CoreNotice(tag: nil, title: "t", body: "b").category, UserNotificationPoster.noticeCategory)
        XCTAssertEqual(a.identifier, "notice:x")
    }
}
