import XCTest
import OrreryBridge
@testable import FeatureNotify

final class NotifyGroupTests: XCTestCase {
    func input(_ id: String, _ status: SessionStatus, files: Int = 0) -> NotifyInput {
        var t = TerminalSession(id: id, title: "T \(id)", cwd: "/w/\(id)", status: status, waitingFor: status == .waiting ? "question" : nil)
        if files > 0 { t.diff = GitDiffStat(files: files, insertions: 1, deletions: 1) }
        return NotifyInput(session: SessionRef(id: id), project: "/w/\(id)", terminal: t)
    }

    func testCoreGroupMergesInsideWindow() {
        let a = NotifyGroup.join(nil, atMs: 1000, member: NotifyGroupMember(id: "a", name: "A", waiting: false))
        XCTAssertFalse(a.merged)
        let b = NotifyGroup.join(a, atMs: 3000, member: NotifyGroupMember(id: "b", name: "B", waiting: true))
        XCTAssertTrue(b.merged)
        XCTAssertEqual(b.leadId, "b")
        XCTAssertEqual(b.tag, a.tag)
        let late = NotifyGroup.join(b, atMs: 1000 + NotifyGroup.windowMs + 1, member: NotifyGroupMember(id: "c", name: "C", waiting: false))
        XCTAssertFalse(late.merged)
    }

    @MainActor
    func testNotifierMergesDoneAndWaitingWithin8Seconds() {
        let n = Notifier(poster: RecordingPoster())
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working), input("b", .working), input("c", .working)], now: t0)
        let first = n.observe([input("a", .done, files: 1), input("b", .working), input("c", .working)], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/a"])
        let second = n.observe([input("a", .done, files: 1), input("b", .waiting), input("c", .working)], now: t0.addingTimeInterval(3))
        XCTAssertEqual(second.count, 1)
        XCTAssertTrue(second[0].id.hasPrefix("ccm-group|"))
        XCTAssertEqual(second[0].session, "b")
        XCTAssertEqual(Set(second[0].replaces), ["session:local/a", "session:local/b"])
        XCTAssertFalse(second[0].reply)
        let later = n.observe([input("a", .done, files: 1), input("b", .waiting), input("c", .error)], now: t0.addingTimeInterval(4))
        XCTAssertEqual(later.map(\.id), ["session:local/c"])
        let fresh = n.observe([input("a", .working), input("b", .waiting), input("c", .waiting)], now: t0.addingTimeInterval(20))
        XCTAssertEqual(fresh.map(\.id), ["session:local/c"])
    }
}
