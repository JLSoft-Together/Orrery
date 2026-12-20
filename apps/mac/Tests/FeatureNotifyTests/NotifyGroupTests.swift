import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureNotify

actor SlowFirstPoster: NotificationPoster {
    private(set) var posted: [String] = []
    private var calls = 0

    func post(_ n: OutgoingNotification) async {
        calls += 1
        if calls == 1 { try? await Task.sleep(nanoseconds: 80_000_000) }
        posted.append(n.id)
    }
}

actor HangFirstPoster: NotificationPoster {
    private(set) var posted: [String] = []
    private var calls = 0

    func post(_ n: OutgoingNotification) async {
        calls += 1
        if calls == 1 { try? await Task.sleep(nanoseconds: 1_500_000_000) }
        posted.append(n.id)
    }
}

final class NotifyGroupTests: XCTestCase {
    func input(_ id: String, _ status: SessionStatus, files: Int = 0, project: String? = nil) -> NotifyInput {
        var t = TerminalSession(id: id, title: "T \(id)", cwd: "/w/\(id)", status: status, waitingFor: status == .waiting ? "question" : nil)
        if files > 0 { t.diff = GitDiffStat(files: files, insertions: 1, deletions: 1) }
        return NotifyInput(session: SessionRef(id: id), project: project ?? "/w/\(id)", terminal: t)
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
    func testNotifierMergesDoneAndWaitingWithin8SecondsAndKeepsWaitingReply() {
        let n = Notifier(poster: RecordingPoster())
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working), input("b", .working), input("c", .working)], now: t0)
        let first = n.observe([input("a", .done, files: 1), input("b", .working), input("c", .working)], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/a"])
        let second = n.observe([input("a", .done, files: 1), input("b", .waiting), input("c", .working)], now: t0.addingTimeInterval(3))
        XCTAssertEqual(second.count, 2)
        XCTAssertEqual(second[0].id, "session:local/b")
        XCTAssertTrue(second[0].reply)
        XCTAssertTrue(second[0].replaces.isEmpty)
        let group = second[1]
        XCTAssertTrue(group.id.hasPrefix("ccm-group|"))
        XCTAssertEqual(group.session, "b")
        XCTAssertEqual(group.replaces, ["session:local/a"])
        XCTAssertFalse(group.reply)
        let later = n.observe([input("a", .done, files: 1), input("b", .waiting), input("c", .error)], now: t0.addingTimeInterval(4))
        XCTAssertEqual(later.map(\.id), ["session:local/c"])
        let fresh = n.observe([input("a", .working), input("b", .waiting), input("c", .waiting)], now: t0.addingTimeInterval(20))
        XCTAssertEqual(fresh.map(\.id), ["session:local/c"])
    }

    @MainActor
    func testTwoWaitingLocalKeepEachReplyAndNothingIsReplaced() {
        let n = Notifier(poster: RecordingPoster())
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working), input("b", .working)], now: t0)
        let first = n.observe([input("a", .waiting), input("b", .working)], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/a"])
        XCTAssertTrue(first[0].reply)
        let second = n.observe([input("a", .waiting), input("b", .waiting)], now: t0.addingTimeInterval(2))
        XCTAssertEqual(second.count, 2)
        XCTAssertEqual(second[0].id, "session:local/b")
        XCTAssertTrue(second[0].reply)
        XCTAssertTrue(second[1].id.hasPrefix("ccm-group|"))
        XCTAssertTrue(second[1].replaces.isEmpty)
        XCTAssertEqual(second[1].title, L.f("notify.group.waiting", 2))
    }

    @MainActor
    func testHeldEventDoesNotJoinGroup() {
        let n = Notifier(poster: RecordingPoster(), policy: NotifyPolicy(perProject: 1, window: 60))
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/p"), input("b", .working, project: "/p"), input("c", .working, project: "/q")], now: t0)
        let first = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .working, project: "/p"), input("c", .working, project: "/q")], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/a"])
        let held = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .done, files: 1, project: "/p"), input("c", .working, project: "/q")], now: t0.addingTimeInterval(1))
        XCTAssertTrue(held.isEmpty)
        let other = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .done, files: 1, project: "/p"), input("c", .done, files: 1, project: "/q")], now: t0.addingTimeInterval(2))
        XCTAssertEqual(other.count, 1)
        XCTAssertTrue(other[0].id.hasPrefix("ccm-group|"))
        XCTAssertEqual(other[0].title, L.f("notify.group.done", 2))
        XCTAssertEqual(other[0].body, "T a, T c")
    }

    @MainActor
    func testPostsRunInOrderEvenWhenFirstIsSlow() async {
        let poster = SlowFirstPoster()
        let n = Notifier(poster: poster)
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working), input("b", .working)], now: t0)
        n.observe([input("a", .done, files: 1), input("b", .working)], now: t0)
        n.observe([input("a", .done, files: 1), input("b", .waiting)], now: t0.addingTimeInterval(1))
        await n.flush()
        let posted = await poster.posted
        XCTAssertEqual(posted.count, 3)
        XCTAssertEqual(posted[0], "session:local/a")
        XCTAssertEqual(posted[1], "session:local/b")
        XCTAssertTrue(posted[2].hasPrefix("ccm-group|"))
    }

    @MainActor
    func testMergedWaitingReplyKeepsThePolicyCoalescedCount() {
        let n = Notifier(poster: RecordingPoster(), policy: NotifyPolicy(perProject: 1, window: 3))
        let t0 = Date(timeIntervalSince1970: 10_000)
        let idle = [input("a", .working, project: "/p"), input("b", .working, project: "/p"), input("c", .working, project: "/p")]
        n.observe(idle, now: t0)
        let first = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .working, project: "/p"), input("c", .working, project: "/p")], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/a"])
        let held = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .done, files: 1, project: "/p"), input("c", .working, project: "/p")], now: t0.addingTimeInterval(1))
        XCTAssertTrue(held.isEmpty)
        let out = n.observe([input("a", .done, files: 1, project: "/p"), input("b", .done, files: 1, project: "/p"), input("c", .waiting, project: "/p")], now: t0.addingTimeInterval(4))
        XCTAssertEqual(out.count, 2)
        XCTAssertEqual(out[0].id, "session:local/c")
        XCTAssertTrue(out[0].reply)
        XCTAssertTrue(out[0].body.contains(L.f("notify.more", 1)))
        XCTAssertTrue(out[1].id.hasPrefix("ccm-group|"))
    }

    @MainActor
    func testHungPostDoesNotBlockLaterNotifications() async {
        let poster = HangFirstPoster()
        let n = Notifier(poster: poster, postTimeout: .milliseconds(60))
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/p"), input("b", .working, project: "/q")], now: t0)
        n.observe([input("a", .done, files: 1, project: "/p"), input("b", .working, project: "/q")], now: t0)
        n.observe([input("a", .done, files: 1, project: "/p"), input("b", .done, files: 1, project: "/q")], now: t0.addingTimeInterval(20))
        await n.flush()
        let posted = await poster.posted
        XCTAssertEqual(posted, ["session:local/b"])
    }

    @MainActor
    func testGroupStateIsClearedAfterWindow() {
        let n = Notifier(poster: RecordingPoster())
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working), input("b", .working)], now: t0)
        n.observe([input("a", .done, files: 1), input("b", .working)], now: t0)
        XCTAssertTrue(n.hasGroup)
        n.observe([input("a", .done, files: 1), input("b", .working)], now: t0.addingTimeInterval(9))
        XCTAssertFalse(n.hasGroup)
    }
}
