import XCTest
@testable import OrreryBridge

final class AdoptStateTests: XCTestCase {
    private func event(_ stage: String, flow: String = "adopt-1", extra: [String: JSONValue] = [:]) -> JSONValue {
        var o: [String: JSONValue] = [
            "kind": .string("flow"), "flow": .string(flow), "terminalId": .string("t1"), "sessionId": .string("s-1"),
            "preset": .string("claude"), "cwd": .string("/w/app"), "title": .string("Fix login"), "stage": .string(stage),
        ]
        o.merge(extra) { _, b in b }
        return .object(o)
    }

    private var external: JSONValue {
        .object(["kind": .string("external"), "ids": .array([.string("t1"), .string("t2")])])
    }

    func testFlowWaitsAsksThenOpensOnce() {
        var s = AdoptState()
        XCTAssertEqual(s.apply(external), .external)
        XCTAssertEqual(s.external, ["t1", "t2"])
        XCTAssertEqual(s.apply(event("waiting")), .live)
        XCTAssertEqual(s.apply(event("asking")), .live)
        XCTAssertEqual(s.flows.count, 1)
        XCTAssertEqual(s.liveFlow(for: "t1")?.bannerKey, "adopt.banner.asking")
        guard case .open(let f) = s.apply(event("open")) else { return XCTFail("open") }
        XCTAssertEqual(f.cwd, "/w/app")
        XCTAssertTrue(s.flows.isEmpty)
        XCTAssertEqual(s.external, ["t2"])
        XCTAssertEqual(s.apply(event("open")), .none)
    }

    func testLateEventsNeverResurrectAFinishedFlow() {
        var s = AdoptState()
        _ = s.apply(event("open"))
        XCTAssertEqual(s.apply(event("waiting")), .none)
        XCTAssertEqual(s.apply(event("stopping")), .none)
        XCTAssertEqual(s.apply(event("failed")), .none)
        XCTAssertTrue(s.flows.isEmpty)
    }

    func testCancelAndFailureEndTheFlow() {
        var s = AdoptState()
        _ = s.apply(event("waiting"))
        guard case .canceled = s.apply(event("canceled")) else { return XCTFail("canceled") }
        _ = s.apply(event("stopping", flow: "adopt-2"))
        XCTAssertEqual(s.liveFlow(for: "t1")?.canCancel, false)
        guard case .failed(let f) = s.apply(event("failed", flow: "adopt-2", extra: ["reason": .string("stuck")])) else { return XCTFail("failed") }
        XCTAssertEqual(AdoptChannel.reasonKey(f.reason ?? ""), "adopt.r.stuck")
        XCTAssertTrue(s.flows.isEmpty)
        XCTAssertEqual(s.apply(.object(["kind": .string("flow")])), .none)
        XCTAssertEqual(s.apply(.object(["kind": .string("other")])), .none)
    }

    func testSeedNeverOverridesNewerEvents() {
        var s = AdoptState()
        let revision = s.externalRevision
        _ = s.apply(external)
        XCTAssertFalse(s.seedExternal(["old"], ifRevision: revision))
        XCTAssertEqual(s.external, ["t1", "t2"])
        XCTAssertTrue(s.seedExternal(["t3"], ifRevision: s.externalRevision))
        _ = s.apply(event("asking"))
        _ = s.apply(event("canceled", flow: "gone"))
        s.seedFlows([AdoptFlow.parse(event("waiting"))!, AdoptFlow.parse(event("waiting", flow: "gone"))!])
        XCTAssertEqual(s.flows.map(\.stage), ["asking"])
    }

    func testStartReplyParsesPlanStampFreshAndErrors() {
        let ok: JSONValue = .object(["ok": .bool(true), "plan": .string("busy"), "terminalId": .string("t1"), "stamp": .string("s1"), "fresh": .bool(true)])
        guard case .success(let s) = AdoptStarted.parse(ok) else { return XCTFail("parse") }
        XCTAssertEqual(s.plan, .busy)
        XCTAssertTrue(s.fresh)
        XCTAssertEqual(AdoptChannel.confirm(s), [.object(["op": .string("confirm"), "terminalId": .string("t1"), "stamp": .string("s1")])])
        XCTAssertEqual(AdoptStarted.parse(.object(["ok": .bool(false), "error": .string("inPane")])), .failure(AdoptError("inPane")))
        XCTAssertEqual(AdoptStarted.parse(.object(["ok": .bool(true), "plan": .string("weird"), "terminalId": .string("t1")])), .failure(AdoptError("other")))
        XCTAssertEqual(AdoptPlan.allCases.map(\.confirmKey), ["adopt.open", "adopt.waitOpen", "adopt.waitOpen", "adopt.open"])
    }

    func testEveryContractErrorHasAReason() {
        let codes = ["notFound", "inPane", "provider", "noSession", "noCwd", "noPid", "self", "unavailable", "newTurn", "pid", "session", "timeout", "stuck", "denied", "stopping", "op"]
        for code in codes {
            let key = AdoptChannel.reasonKey(code)
            XCTAssertTrue(["adopt.r.notFound", "adopt.r.inPane", "adopt.r.provider", "adopt.r.noCwd", "adopt.r.pid", "adopt.r.self", "adopt.r.unavailable", "adopt.r.newTurn", "adopt.r.session", "adopt.r.timeout", "adopt.r.stuck", "adopt.r.denied", "adopt.r.other"].contains(key), code)
        }
        XCTAssertEqual(AdoptChannel.reasonKey("noPid"), "adopt.r.pid")
        XCTAssertEqual(AdoptChannel.reasonKey("noSession"), "adopt.r.provider")
    }

    func testAdoptEventIsForwardedFromCore() {
        XCTAssertTrue(ChannelEventBridge.forwarded.contains(AdoptChannel.event))
    }
}
