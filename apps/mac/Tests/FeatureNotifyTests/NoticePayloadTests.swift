import XCTest
import UserNotifications
import OrreryBridge
@testable import FeatureNotify

final class NoticePayloadTests: XCTestCase {
    func testSanitizeMasksSecretsAndCapsAt120() {
        let raw = "Run with token=abc123def456 and sk-proj1234567890ABCDEF then Bearer abcdefghijklmnop1234\nnext"
        let out = NotificationText.sanitize(raw)
        XCTAssertFalse(out.contains("abc123def456"))
        XCTAssertFalse(out.contains("proj1234567890"))
        XCTAssertFalse(out.contains("abcdefghijklmnop1234"))
        XCTAssertFalse(out.contains("\n"))
        XCTAssertTrue(out.contains("sk-****"))
        let long = NotificationText.sanitize(String(repeating: "word ", count: 80))
        XCTAssertEqual(long.count, 120)
        XCTAssertTrue(long.hasSuffix("…"))
    }

    func testPlanSanitizesTitleAndBody() {
        let n = CoreNotice(tag: "t", title: "T", body: "password: hunter2 " + String(repeating: "x", count: 300))
        let p = NoticePlanner.plan(n)
        XCTAssertLessThanOrEqual(p.content.body.count, 120)
        XCTAssertFalse(p.content.body.contains("hunter2"))
        XCTAssertEqual(p.identifier, "notice:t")
        XCTAssertNil(p.category)
        XCTAssertEqual(p.content.categoryIdentifier, UserNotificationPoster.noticeCategory)
    }

    func testOnlyTheTestNoticeShowsWhileTheAppIsInFront() {
        XCTAssertTrue(NoticePlanner.showsInFront("agent-monitor://focus?k=a&test=1"))
        for link in [nil, "", "agent-monitor://focus?k=a", "agent-monitor://focus?k=a&t=s1", "agent-monitor://focus?k=a&page=disk", "https://example.com/?test=1"] {
            XCTAssertFalse(NoticePlanner.showsInFront(link), link ?? "nil")
        }
    }

    func testMenuActionsMapToLinksWithoutForeground() {
        let a = (id: "agent-monitor://menu?k=1&p=2&s=3&i=1", label: "Yes")
        let b = (id: "agent-monitor://snooze?k=1", label: "Snooze")
        let c = (id: "agent-monitor://focus?k=1", label: "Open")
        let p = NoticePlanner.plan(CoreNotice(tag: "m", title: "t", body: "b", actions: [a, b, c], link: "agent-monitor://focus?k=1"))
        let actions = p.category?.actions ?? []
        XCTAssertEqual(actions.map(\.identifier), ["notice:" + a.id, "notice:" + b.id, "notice:" + c.id])
        XCTAssertEqual(actions.map { $0.options.contains(.foreground) }, [false, false, true])
        XCTAssertEqual(p.content.userInfo["notice"] as? String, "agent-monitor://focus?k=1")
    }

    func testReplyCategoryHasTextInputAfterChoices() {
        let spec = NoticeReplySpec(paneKey: "pk", itemId: "it", stamp: "st", placeholder: "Type", sendLabel: "Send")
        let n = CoreNotice(tag: "r", title: "t", body: "b", actions: (1...5).map { (id: "a\($0)", label: "L\($0)") }, reply: spec)
        let p = NoticePlanner.plan(n)
        let actions = p.category?.actions ?? []
        XCTAssertEqual(actions.count, NoticePlanner.maxActions)
        let reply = actions.last as? UNTextInputNotificationAction
        XCTAssertEqual(reply?.identifier, NoticePlanner.replyAction)
        XCTAssertEqual(reply?.textInputButtonTitle, "Send")
        XCTAssertEqual(reply?.textInputPlaceholder, "Type")
        XCTAssertTrue(n.category.hasPrefix("\(UserNotificationPoster.noticeCategory).input."))
        XCTAssertEqual(p.content.userInfo["pane"] as? String, "pk")
        XCTAssertEqual(p.content.userInfo["item"] as? String, "it")
        XCTAssertEqual(p.content.userInfo["stamp"] as? String, "st")
    }

    func testDismissUsesCustomDismissOption() {
        let p = NoticePlanner.plan(CoreNotice(tag: "d", title: "t", body: "b", dismiss: "agent-monitor://snooze?k=1"))
        XCTAssertEqual(p.category?.options.contains(.customDismissAction), true)
        XCTAssertEqual(p.content.userInfo["dismiss"] as? String, "agent-monitor://snooze?k=1")
    }

    func testCategoryRegistryEvictsOldestBeyond32() {
        var r = CategoryRegistry()
        for i in 0..<CategoryRegistry.capacity { XCTAssertTrue(r.touch("c\(i)").isEmpty) }
        XCTAssertTrue(r.touch("c0").isEmpty)
        XCTAssertEqual(r.touch("new"), ["c1"])
        XCTAssertEqual(r.order.count, CategoryRegistry.capacity)
    }

    func testSessionNotificationBodyIsMaskedAndCapped() {
        let e = NotifyEvent(session: SessionRef(id: "s"), project: "/p", title: "T", kind: .waiting, detail: "export API_KEY=zzz999 " + String(repeating: "q", count: 400))
        let n = OutgoingNotification.make(e, coalesced: 0)
        XCTAssertLessThanOrEqual(n.body.count, 120)
        XCTAssertFalse(n.body.contains("zzz999"))
    }
}
