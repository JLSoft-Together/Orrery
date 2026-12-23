import XCTest
@testable import AppShell

final class LinkTests: XCTestCase {
    func testRoutesEachKind() {
        XCTAssertEqual(LinkRouter.route("agent-monitor://open?agent=codex&cwd=/Users/a/p"), .open)
        XCTAssertEqual(LinkRouter.route("agent-monitor://open?cwd=/Users/a/p"), .open)
        XCTAssertEqual(LinkRouter.route("agent-monitor://focus?k=abc&t=t1"), .focus)
        XCTAssertEqual(LinkRouter.route("agent-monitor://menu?k=a&p=p&s=s&i=1"), .menu)
        XCTAssertEqual(LinkRouter.route("agent-monitor://snooze?min=15"), .snooze)
        XCTAssertEqual(LinkRouter.route("AGENT-MONITOR://focus?k=abc"), .focus)
    }

    func testBrokenLinksAreDropped() {
        XCTAssertNil(LinkRouter.route("https://example.com"))
        XCTAssertNil(LinkRouter.route("agent-monitor://unknown"))
        XCTAssertNil(LinkRouter.route("agent-monitor://open"))
        XCTAssertNil(LinkRouter.route("agent-monitor://open?cwd=relative"))
        XCTAssertNil(LinkRouter.route("agent-monitor://open?cwd=//server/share"))
        XCTAssertNil(LinkRouter.route("agent-monitor://open?agent=evil&cwd=/a"))
        XCTAssertNil(LinkRouter.route("agent-monitor://open?cwd=" + String(repeating: "a", count: 1030)))
        XCTAssertNil(LinkRouter.route("agent-monitor://open?cwd=/a%00b"))
        XCTAssertNil(LinkRouter.route("agent-monitor://focus"))
        XCTAssertNil(LinkRouter.route("agent-monitor://focus?k="))
        XCTAssertNil(LinkRouter.route(""))
    }

    func testQueueHoldsUntilReadyThenDrainsInOrder() {
        var q = LinkQueue()
        XCTAssertNil(q.offer("a"))
        XCTAssertNil(q.offer("b"))
        XCTAssertEqual(q.markReady(), ["a", "b"])
        XCTAssertEqual(q.offer("c"), "c")
        XCTAssertTrue(q.waiting.isEmpty)
    }

    func testQueueKeepsLastTen() {
        var q = LinkQueue()
        for i in 0..<13 { _ = q.offer("l\(i)") }
        XCTAssertEqual(q.markReady(), (3..<13).map { "l\($0)" })
    }

    @MainActor
    func testColdLinkWaitsForCoreThenDeliversOnce() {
        let intake = LinkIntake()
        intake.receive("agent-monitor://focus?k=k1")
        intake.receive("bad://x")
        intake.receive("agent-monitor://snooze?min=5")
        var got: [String] = []
        intake.attach { got.append($0); return true }
        XCTAssertEqual(got, ["agent-monitor://focus?k=k1", "agent-monitor://snooze?min=5"])
        intake.receive("agent-monitor://menu?k=a")
        XCTAssertEqual(got.count, 3)
    }

    @MainActor
    func testALinkThatOpenedTheAppIsPassedToTheRunningBuildAndStillKept() {
        let intake = LinkIntake()
        XCTAssertEqual(intake.launchArgs(["--hidden"]), ["--hidden"])
        intake.receive("agent-monitor://focus?k=k1")
        intake.receive("bad://x")
        XCTAssertEqual(intake.launchArgs(["--hidden"]), ["--hidden", "agent-monitor://focus?k=k1"])
        var got: [String] = []
        intake.attach { got.append($0); return true }
        XCTAssertEqual(got, ["agent-monitor://focus?k=k1"])
        XCTAssertEqual(intake.launchArgs([]), [])
    }

    @MainActor
    func testABurstIsPassedInOrderAndLinksThatArriveMeanwhileAreNotLostOrSentTwice() {
        let intake = LinkIntake()
        let link = { (i: Int) in "agent-monitor://focus?k=\(i)" }
        for i in 0..<12 { intake.receive(link(i)) }
        XCTAssertEqual(intake.launchArgs(["--hidden"]), ["--hidden"] + (2..<12).map(link))
        XCTAssertEqual(intake.late { intake.receive(link(12)); intake.receive(link(13)) }, [link(12), link(13)])
        var got: [String] = []
        intake.attach { got.append($0); return true }
        XCTAssertEqual(got, [link(12), link(13)])
    }

    @MainActor
    func testRunningLinkGoesStraightToCore() {
        let intake = LinkIntake()
        var got: [String] = []
        intake.attach { got.append($0); return true }
        intake.receive("agent-monitor://open?cwd=/tmp/p")
        intake.receive("agent-monitor://open?cwd=nope")
        XCTAssertEqual(got, ["agent-monitor://open?cwd=/tmp/p"])
    }

    func testDifferentChannelDialogUsesAskQuitKeys() {
        let copy = InstancePolicy.askQuit(channel: "stable", version: "4.3.0", s: { "s:\($0)" }, f: { "f:\($0):\($1):\($2)" })
        XCTAssertEqual(copy.title, "s:instance.askQuit.title")
        XCTAssertEqual(copy.message, "f:instance.askQuit.message:stable:4.3.0")
        XCTAssertEqual(copy.confirm, "s:instance.askQuit.confirm")
        XCTAssertEqual(copy.cancel, "s:action.cancel")
    }
}
