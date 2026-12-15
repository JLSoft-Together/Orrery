import XCTest
@testable import OrreryBridge

final class MonitorStateTests: XCTestCase {
    private func msg(_ json: String) -> ServerMessage {
        MonitorWire.parse(json)!
    }

    private func base() -> MonitorState {
        var s = MonitorState()
        s.apply(msg(#"{"seq":10,"events":[{"type":"snapshot","payload":{"terminals":[{"id":"a","title":"A","status":"working","gitBranch":"main","waitingFor":"x"}],"agents":[{"id":"a:main","terminalId":"a","role":"main","status":"working","model":"claude-opus-5-5"}],"activity":[]}}]}"#))
        return s
    }

    func testSnapshotThenPatchMergesAndNullRemoves() {
        var s = base()
        XCTAssertEqual(s.lastSeq, 10)
        let out = s.apply(msg(#"{"seq":11,"events":[{"type":"terminal.updated","payload":{"id":"a","status":"waiting","waitingFor":null,"alias":"Renamed"}}]}"#))
        XCTAssertEqual(out, .applied)
        let t = s.terminals["a"]!
        XCTAssertEqual(t.status, .waiting)
        XCTAssertNil(t.waitingFor)
        XCTAssertEqual(t.gitBranch, "main")
        XCTAssertEqual(t.displayName, "Renamed")
    }

    func testGapIsReportedAndNotApplied() {
        var s = base()
        let out = s.apply(msg(#"{"seq":13,"events":[{"type":"terminal.removed","payload":{"id":"a"}}]}"#))
        XCTAssertEqual(out, .gap)
        XCTAssertNotNil(s.terminals["a"])
    }

    func testDirectMessagesSkipSequence() {
        var s = base()
        let out = s.apply(msg(#"{"seq":99,"direct":true,"events":[{"type":"limits.updated","payload":{"fiveHour":{"usedPct":40},"updatedAt":"x"}}]}"#))
        XCTAssertEqual(out, .applied)
        XCTAssertEqual(s.lastSeq, 10)
        XCTAssertEqual(s.limits?.fiveHour?.usedPct, 40)
    }

    func testCreateRemoveAndAgents() {
        var s = base()
        s.apply(msg(#"{"seq":11,"events":[{"type":"terminal.created","payload":{"id":"b","title":"B","status":"idle"}},{"type":"agent.created","payload":{"id":"b:1","terminalId":"b","role":"subagent","status":"working"}}]}"#))
        XCTAssertEqual(s.orderedTerminals.map(\.id), ["a", "b"])
        XCTAssertEqual(s.agents(of: "b").count, 1)
        s.apply(msg(#"{"seq":12,"events":[{"type":"agent.updated","payload":{"id":"b:1","status":"completed"}},{"type":"terminal.removed","payload":{"id":"a"}}]}"#))
        XCTAssertEqual(s.agents["b:1"]?.status, .done)
        XCTAssertEqual(s.orderedTerminals.map(\.id), ["b"])
    }

    func testStaleSeqIgnored() {
        var s = base()
        XCTAssertEqual(s.apply(msg(#"{"seq":9,"events":[]}"#)), .stale)
    }

    func testActivityIsCapped() {
        var s = base()
        for i in 0..<(MonitorState.activityCap + 20) {
            s.apply(.activity(ActivityEvent(id: "\(i)", at: "", kind: "tool.started", terminalId: "a")))
        }
        XCTAssertEqual(s.activity.count, MonitorState.activityCap)
        XCTAssertEqual(s.activity.last?.id, "\(MonitorState.activityCap + 19)")
    }

    func testSnapshotRoundTripThroughCache() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let cache = SnapshotCache(url: dir.appendingPathComponent("s.json"))
        let snap = SampleData.snapshot()
        cache.save(snap)
        let loaded = try XCTUnwrap(cache.load())
        XCTAssertEqual(loaded.terminals.map(\.id), snap.terminals.map(\.id))
        XCTAssertEqual(MonitorState(snapshot: loaded).terminals.count, 4)
    }

    @MainActor
    func testStoreConsumesFixtureSource() async throws {
        let store = MonitorStore(source: FixtureSource())
        store.start()
        for _ in 0..<50 where store.state.terminals.isEmpty {
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(store.connection, .fixture)
        XCTAssertEqual(store.state.terminals.count, 4)
        XCTAssertFalse(store.isStale)
        store.stop()
    }

    func testSourceFactory() {
        XCTAssertTrue(SourceFactory.make(environment: ["ORRERY_SOURCE": "fixture"]) is FixtureSource)
        let dev = SourceFactory.make(environment: ["ORRERY_SOURCE": "dev", "ORRERY_DEV_CORE_URL": "ws://127.0.0.1:4417/ws"]) as? DevCoreSource
        XCTAssertEqual(dev?.url.port, 4417)
        XCTAssertEqual((SourceFactory.make(environment: ["ORRERY_SOURCE": "dev"]) as? DevCoreSource)?.url.port, 4417)
        XCTAssertTrue(SourceFactory.make(environment: [:], slot: CoreSlot()) is FfiCoreSource)
        XCTAssertTrue(SourceFactory.make(environment: [:]) is FixtureSource)
        XCTAssertEqual(SourceFactory.kind([:]), .core)
    }
}
