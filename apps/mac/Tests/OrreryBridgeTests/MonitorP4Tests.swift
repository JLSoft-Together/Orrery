import XCTest
@testable import OrreryBridge

final class MonitorP4Tests: XCTestCase {
    func message(_ events: String, seq: Int? = nil, direct: Bool = false) -> ServerMessage {
        let s = seq.map { "\"seq\":\($0)," } ?? ""
        return MonitorWire.parse("{\(s)\"direct\":\(direct),\"events\":[\(events)]}")!
    }

    func testToolSpanUpsertAndReplace() {
        var state = MonitorState(snapshot: MonitorSnapshot(terminals: [TerminalSession(id: "t1", title: "a", status: .working)], agents: []))
        state.apply(message(#"{"type":"tool.span","payload":{"id":"s1","terminalId":"t1","agentId":"t1:main","tool":"Read","start":"2026-12-15T01:00:00.000Z","path":"/x/a.swift","access":"read"}}"#))
        state.apply(message(#"{"type":"tool.span","payload":{"id":"s1","terminalId":"t1","agentId":"t1:main","tool":"Read","start":"2026-12-15T01:00:00.000Z","end":"2026-12-15T01:00:02.000Z","outcome":"ok","path":"/x/a.swift","access":"read"}}"#))
        XCTAssertEqual(state.spans.spans(of: "t1").count, 1)
        XCTAssertEqual(state.spans.spans(of: "t1").first?.outcome, .ok)
        state.apply(message(#"{"type":"toolSpans.data","payload":{"spans":[{"id":"s9","terminalId":"t2","agentId":"m","tool":"Bash","start":"2026-12-15T01:00:00.000Z","outcome":"weird","access":"exec"}]}}"#, direct: true))
        XCTAssertEqual(state.spans.spans(of: "t1").count, 0)
        XCTAssertEqual(state.spans.spans(of: "t2").first?.outcome, .unknown)
        XCTAssertEqual(state.spans.spans(of: "t2").first?.access, .unknown)
    }

    func testSpanCapAndDropOnRemove() {
        var log = SpanLog()
        for i in 0..<(SpanLog.capPerTerminal + 50) {
            log.upsert(ToolSpan(id: "s\(i)", terminalId: "t", agentId: "a", tool: "Read", start: "2026-12-15T01:00:00Z"))
        }
        XCTAssertEqual(log.spans(of: "t").count, SpanLog.capPerTerminal)
        XCTAssertEqual(log.spans(of: "t").first?.id, "s50")
        let rev = log.revision
        log.drop("t")
        XCTAssertGreaterThan(log.revision, rev)
        XCTAssertTrue(log.spans(of: "t").isEmpty)
    }

    func testUsageEventsMergeAndRoots() {
        var state = MonitorState()
        state.apply(message(#"{"type":"usage.reset","payload":{"buckets":[{"key":"k1","day":"2026-12-15","model":"m","project":"p","messages":1,"input":10,"output":2,"cacheWrite5m":0,"cacheWrite1h":0,"cacheRead":5}],"scan":{"state":"scanning","filesDone":1,"filesTotal":4}}}"#))
        state.apply(message(#"{"type":"usage.updated","payload":{"buckets":[{"key":"k1","day":"2026-12-15","model":"m","project":"p","messages":3,"input":30,"output":6,"cacheWrite5m":1,"cacheWrite1h":1,"cacheRead":9},{"key":"k2","day":"2026-12-14","model":"m","project":"q","messages":1,"input":1,"output":1,"cacheWrite5m":0,"cacheWrite1h":0,"cacheRead":0}]}}"#))
        state.apply(message(#"{"type":"usage.roots","payload":{"roots":{"/a/b":"/a"}}}"#))
        state.apply(message(#"{"type":"usage.scan","payload":{"state":"ready","filesDone":4,"filesTotal":4}}"#))
        XCTAssertEqual(state.usage?.buckets.count, 2)
        XCTAssertEqual(state.usage?.buckets.first?.messages, 3)
        XCTAssertEqual(state.usage?.buckets.first?.tokens, 30 + 6 + 2 + 9)
        XCTAssertEqual(state.usage?.roots?["/a/b"], "/a")
        XCTAssertEqual(state.usage?.scan?.state, .ready)
        XCTAssertEqual(UsageSnapshot.projectKey("D:\\work\\demo\\android-ads"), "D--work-demo-android-ads")
    }

    func testDevSnapshotCarriesUsageAndLimitsExtras() throws {
        let url = Bundle.module.url(forResource: "dev-core-snapshot", withExtension: "json", subdirectory: "Fixtures")!
        let data = try Data(contentsOf: url)
        let value = try JSONDecoder().decode(JSONValue.self, from: data)
        let payload = value["events"].flatMap { if case .array(let a) = $0 { a.first?["payload"] } else { nil } } ?? value["payload"] ?? value
        let snap = try XCTUnwrap(payload.decode(MonitorSnapshot.self))
        XCTAssertFalse(snap.usage?.buckets.isEmpty ?? true)
        XCTAssertNotNil(snap.terminals.first?.processId)
        let limits = try JSONDecoder().decode(PlanLimits.self, from: Data(#"{"fiveHour":{"usedPct":41.5,"resetsAt":"2026-12-15T05:00:00Z","forecast":{"pctPerHour":8,"fullAt":"2026-12-15T09:00:00Z","beforeReset":false}},"updatedAt":"2026-12-15T01:00:00Z","plan":"pro"}"#.utf8))
        XCTAssertEqual(limits.fiveHour?.forecast?.pctPerHour, 8)
        XCTAssertEqual(limits.plan, "pro")
    }

    func testClientCommandsJSON() {
        XCTAssertEqual(ClientCommand.toolSpans(terminalId: nil).json, #"{"type":"toolSpans.get"}"#)
        XCTAssertEqual(ClientCommand.alias(terminalId: "t", alias: nil).json, #"{"alias":null,"terminalId":"t","type":"terminal.alias"}"#)
        XCTAssertEqual(ClientCommand.alias(terminalId: "t", alias: "A").json, #"{"alias":"A","terminalId":"t","type":"terminal.alias"}"#)
        XCTAssertEqual(ClientCommand.dismiss(terminalId: "t").json, #"{"terminalId":"t","type":"terminal.dismiss"}"#)
        XCTAssertEqual(ClientCommand.favoriteToggle(terminalId: "t").json, #"{"terminalId":"t","type":"favorite.toggle"}"#)
    }

    @MainActor
    func testOptimisticAliasAndDismissOnlyForEnded() {
        var live = TerminalSession(id: "t1", title: "a", status: .working)
        live.processId = 42
        var ended = TerminalSession(id: "t2", title: "b", status: .done)
        ended.endedAt = "2026-12-15T01:00:00Z"
        let store = MonitorStore(source: FixtureSource(), seed: MonitorSnapshot(terminals: [live, ended], agents: []))
        store.send(.alias(terminalId: "t1", alias: "Renamed"))
        XCTAssertEqual(store.state.terminals["t1"]?.displayName, "Renamed")
        store.send(.alias(terminalId: "t1", alias: nil))
        XCTAssertEqual(store.state.terminals["t1"]?.displayName, "a")
        store.send(.dismiss(terminalId: "t1"))
        XCTAssertNotNil(store.state.terminals["t1"])
        store.send(.dismiss(terminalId: "t2"))
        XCTAssertNil(store.state.terminals["t2"])
    }

    func testAliasEditRules() {
        var t = TerminalSession(id: "t1", title: "Title", status: .idle)
        var edit = AliasEdit()
        edit.begin(SessionRef(id: "t1"), current: "Title")
        edit.draft = "  New name  "
        let r = edit.finish(t)
        XCTAssertEqual(r?.1, "New name")
        XCTAssertNil(edit.ref)
        edit.begin(SessionRef(id: "t1"), current: "Title")
        edit.draft = "Title"
        XCTAssertNil(edit.finish(t))
        t.alias = "Old"
        edit.begin(SessionRef(id: "t1"), current: "Old")
        edit.draft = ""
        XCTAssertEqual(edit.finish(t).map { $0.1 }, .some(nil))
        edit.begin(SessionRef(id: "t1"), current: "Old")
        edit.draft = String(repeating: "x", count: 500)
        XCTAssertEqual(edit.finish(t)?.1?.count, AliasEdit.maxLength)
    }

    func testProcessGuardAndRecording() {
        XCTAssertFalse(ProcessGuard.allows(0))
        XCTAssertFalse(ProcessGuard.allows(1))
        XCTAssertFalse(ProcessGuard.allows(Int(getpid())))
        XCTAssertTrue(ProcessGuard.allows(90_000))
        let rec = RecordingProcessControl()
        XCTAssertEqual(rec.terminate(pid: 1), .refused)
        XCTAssertEqual(rec.terminate(pid: 90_001), .sent)
        XCTAssertEqual(rec.terminated, [90_001])
    }

    @MainActor
    func testPinsPersistAndPrune() {
        let d = UserDefaults(suiteName: "pins-\(UUID().uuidString)")!
        let pins = SessionPins(defaults: d)
        pins.toggle(SessionRef(id: "a"))
        pins.toggle(SessionRef(machine: "mini", id: "b"))
        XCTAssertTrue(SessionPins(defaults: d).isPinned(SessionRef(machine: "mini", id: "b")))
        pins.prune(alive: [SessionPins.key(SessionRef(id: "a"))])
        XCTAssertEqual(SessionPins(defaults: d).keys, [SessionPins.key(SessionRef(id: "a"))])
        pins.toggle(SessionRef(id: "a"))
        XCTAssertTrue(pins.keys.isEmpty)
    }

    func testFastISOMatchesFormatter() {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        for s in ["2026-12-15T04:14:41.658Z", "2024-02-29T23:59:59.000Z", "1999-01-01T00:00:00.5Z"] {
            XCTAssertEqual(ISOFast.seconds(s)!, f.date(from: s)!.timeIntervalSince1970, accuracy: 0.001, s)
        }
        XCTAssertEqual(ISOFast.seconds("2026-12-15T04:14:41Z")!, ISO8601DateFormatter().date(from: "2026-12-15T04:14:41Z")!.timeIntervalSince1970)
        XCTAssertEqual(ISOFast.seconds("2026-12-15T11:14:41+07:00")!, ISO8601DateFormatter().date(from: "2026-12-15T04:14:41Z")!.timeIntervalSince1970)
        XCTAssertNil(ISOFast.seconds("2026-12-15 04:14:41"))
        XCTAssertNil(ISOFast.seconds("2026-13-15T04:14:41Z"))
        XCTAssertNil(ISOFast.seconds("nope"))
        XCTAssertNotNil(Format.date("2026-12-15T04:14:41.658Z"))
    }

    func testFixtureScaleParse() {
        XCTAssertEqual(FixtureScale.parse("30x6")?.sessions, 30)
        XCTAssertEqual(FixtureScale.parse("30x6")?.agents, 6)
        XCTAssertNil(FixtureScale.parse("x"))
        XCTAssertNil(FixtureScale.parse("0x6"))
        let snap = SampleData.scaled(sessions: 30, agents: 6)
        XCTAssertEqual(snap.terminals.count, 30)
        XCTAssertEqual(snap.agents.count, 180)
    }
}
