import XCTest
@testable import OrreryBridge

@MainActor
final class PlanFeedThrottleTests: XCTestCase {
    func request(_ stamp: String = "s1") -> PlanRequest {
        PlanRequest(id: "t1", cwd: "/p", watch: false, stamp: stamp)
    }

    func feed(_ fake: FakeChannels) -> PlanFeed {
        let f = PlanFeed()
        f.bind(ChannelHub(channels: fake))
        return f
    }

    func testStampOnlyStoredWhenFetchOk() async {
        let fake = FakeChannels()
        let f = feed(fake)
        let r = request()
        await f.refresh(r)
        XCTAssertFalse(f.isCurrent(r))
        await f.refresh(r)
        XCTAssertEqual(fake.called("ccm:chat"), 2)
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        await f.refresh(r)
        XCTAssertTrue(f.isCurrent(r))
        await f.refresh(r)
        XCTAssertEqual(fake.called("ccm:chat"), 3)
    }

    func testThrottleGapsAndIdleGap() {
        var t = PlanThrottle()
        let t0 = ContinuousClock.now
        XCTAssertEqual(t.wait(id: "a", hadPlan: true, now: t0), .zero)
        t.mark("a", now: t0)
        XCTAssertEqual(t.wait(id: "a", hadPlan: true, now: t0 + .seconds(1)), .seconds(2))
        XCTAssertEqual(t.wait(id: "a", hadPlan: true, now: t0 + .seconds(3)), .zero)
        XCTAssertEqual(t.wait(id: "a", hadPlan: false, now: t0 + .seconds(4)), .seconds(6))
        XCTAssertEqual(t.wait(id: "a", hadPlan: false, now: t0 + .seconds(11)), .zero)
        XCTAssertEqual(t.wait(id: "b", hadPlan: false, now: t0), .zero)
        t.forget("a")
        XCTAssertEqual(t.wait(id: "a", hadPlan: false, now: t0), .zero)
    }

    func testFeedThrottlesAfterFetchUsingPlanState() async {
        let fake = FakeChannels()
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.me1))
        let f = feed(fake)
        var clock = ContinuousClock.now
        f.now = { clock }
        XCTAssertEqual(f.throttleWait(for: "t1"), .zero)
        await f.refresh(request())
        clock = clock + .seconds(4)
        XCTAssertEqual(f.throttleWait(for: "t1"), .seconds(6))
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        await f.refresh(request("s2"))
        clock = clock + .seconds(4)
        XCTAssertEqual(f.throttleWait(for: "t1"), .zero)
    }

    func testTurnsCachedUntilLogChanges() async {
        let fake = FakeChannels()
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        let f = feed(fake)
        await f.refresh(request())
        let a = f.turns(for: "t1", stale: false)
        XCTAssertEqual(a.count, 1)
        XCTAssertEqual(f.turns(for: "t1", stale: false), a)
        XCTAssertTrue(f.turns(for: "t1", stale: true).first?.plan?.stale == true)
        fake.set("ccm:chat", PlanJSON.page(items: [PlanJSON.plan(turn: 1), PlanJSON.plan(turn: 2)].joined(separator: ",")))
        await f.refresh(request("s2"))
        XCTAssertEqual(f.turns(for: "t1", stale: false).count, 2)
    }
}
