import Synchronization
import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class CoreEntitiesTests: XCTestCase {
    static func parts(
        full: Bool = false, terminals: [String] = [], agents: [String] = [], activity: [String] = [], spans: [String] = [], spansRemoved: [String] = [],
        limits: String? = nil, codexLimits: String? = nil, favorites: String? = nil, snoozes: String? = nil, resources: String? = nil, usage: String? = nil, history: HistoryEntitiesDto? = nil
    ) -> EntitiesDto {
        EntitiesDto(
            full: full, terminals: terminals, agents: agents, activity: activity, spans: spans, spansRemoved: spansRemoved, limits: limits,
            codexLimits: codexLimits, favorites: favorites, snoozes: snoozes, resources: resources, usage: usage, history: history
        )
    }

    static func frame(
        full: Bool = false, stale: Bool = false, removed: [String] = [], order: [String]? = nil, agentsRemoved: [String] = [], entities: EntitiesDto?
    ) -> FrameDto {
        FrameDto(
            rev: 2, baseRev: 1, full: full, stale: stale, urgent: false, slices: 0, terminals: [], terminalsRemoved: removed, terminalOrder: order,
            agents: [], agentsRemoved: agentsRemoved, links: [], linksRemoved: [], activityAppended: 0, header: nil, rail: nil, tree: nil, statusBar: nil, inbox: nil, usage: nil,
            entities: entities, notify: nil
        )
    }

    static let t1 = #"{"id":"t1","title":"One","status":"working","gitBranch":"main"}"#
    static let t2 = #"{"id":"t2","title":"Two","status":"idle"}"#
    static let agent = #"{"id":"t1:main","terminalId":"t1","role":"main","status":"working"}"#
    static func span(_ id: String, _ terminal: String) -> String {
        #"{"id":"\#(id)","terminalId":"\#(terminal)","agentId":"a","tool":"Edit","start":"2026-12-16T10:00:00.000Z","path":"/w/a.swift","access":"write"}"#
    }
    static func bucket(_ terminal: String, _ ids: [String]) -> String {
        #"{"terminalId":"\#(terminal)","spans":[\#(ids.map { span($0, terminal) }.joined(separator: ","))]}"#
    }
    static func event(_ id: String) -> String {
        #"{"id":"\#(id)","at":"2026-12-16T10:00:00.000Z","kind":"terminal.status","terminalId":"t1"}"#
    }

    static func fullState() -> MonitorState {
        var s = MonitorState()
        let e = CoreEntities(frame: frame(full: true, order: ["t2", "t1"], entities: parts(
            full: true, terminals: [t1, t2], agents: [agent], activity: [event("e1"), event("e2")], spans: [bucket("t1", ["s1"])],
            limits: #"{"updatedAt":"x","fiveHour":{"usedPct":40}}"#, codexLimits: "null", favorites: #"[{"dir":"/w","label":"w","addedAt":"x"}]"#,
            snoozes: #"{"t1":{"until":1900000000000}}"#, resources: #"{"conflicts":[{"port":3000,"sessionId":"t1","at":1}]}"#,
            usage: #"{"buckets":[],"roots":{"/w":"w"}}"#
        )))!
        s.apply(e)
        return s
    }

    func testAFrameWithoutEntitiesGivesNothing() {
        XCTAssertNil(CoreEntities(frame: Self.frame(full: true, entities: nil)))
    }

    func testFullFrameFillsEveryKind() {
        let s = Self.fullState()
        XCTAssertEqual(s.terminalOrder, ["t2", "t1"])
        XCTAssertEqual(s.terminals["t1"]?.gitBranch, "main")
        XCTAssertEqual(s.agents(of: "t1").map(\.id), ["t1:main"])
        XCTAssertEqual(s.activity.map(\.id), ["e1", "e2"])
        XCTAssertEqual(s.spans.spans(of: "t1").map(\.id), ["s1"])
        XCTAssertEqual(s.limits?.fiveHour?.usedPct, 40)
        XCTAssertNil(s.codexLimits)
        XCTAssertEqual(s.favorites.map(\.dir), ["/w"])
        XCTAssertNotNil(s.snoozes["t1"])
        XCTAssertEqual(s.portConflicts.map(\.port), [3000])
        XCTAssertEqual(s.usage?.roots?["/w"], "w")
    }

    func testDeltaReplacesRemovesAndKeepsWhatIsAbsent() {
        var s = Self.fullState()
        let delta = CoreEntities(frame: Self.frame(removed: ["t2"], agentsRemoved: ["t1:main"], entities: Self.parts(
            terminals: [#"{"id":"t1","title":"One","status":"waiting"}"#, #"{"id":"t3","title":"Three","status":"idle"}"#],
            activity: [Self.event("e3")], spans: [Self.bucket("t1", ["s2", "s3"])], limits: "null"
        )))!
        s.apply(delta)
        XCTAssertEqual(s.terminalOrder, ["t1", "t3"])
        XCTAssertEqual(s.terminals["t1"]?.status, .waiting)
        XCTAssertNil(s.terminals["t1"]?.gitBranch)
        XCTAssertTrue(s.agents.isEmpty)
        XCTAssertEqual(s.activity.map(\.id), ["e1", "e2", "e3"])
        XCTAssertEqual(s.spans.spans(of: "t1").map(\.id), ["s2", "s3"])
        XCTAssertNil(s.limits)
        XCTAssertEqual(s.favorites.count, 1)
        XCTAssertEqual(s.portConflicts.count, 1)
        s.apply(CoreEntities(frame: Self.frame(entities: Self.parts(spansRemoved: ["t1"])))!)
        XCTAssertTrue(s.spans.spans(of: "t1").isEmpty)
    }

    func testFullFrameDropsWhatTheCoreNoLongerHas() {
        var s = Self.fullState()
        s.apply(CoreEntities(frame: Self.frame(full: true, order: ["t2"], entities: Self.parts(full: true, terminals: [Self.t2], limits: "null", usage: "null")))!)
        XCTAssertEqual(Array(s.terminals.keys), ["t2"])
        XCTAssertEqual(s.terminalOrder, ["t2"])
        XCTAssertTrue(s.activity.isEmpty)
        XCTAssertTrue(s.spans.spans(of: "t1").isEmpty)
        XCTAssertNil(s.usage)
        XCTAssertEqual(s.favorites.count, 1)
    }

    func testStaleKeepsStateAndMarksTheConnectionUntilTheNextFullFrame() {
        var last: ConnectionState? = .connecting
        let first = CoreEntities.updates(CoreEntities(frame: Self.frame(full: true, entities: Self.parts(full: true, terminals: [Self.t1])))!, last: &last)
        XCTAssertEqual(first.count, 2)
        XCTAssertEqual(first.first, .state(.live))
        let stale = CoreEntities.updates(CoreEntities(frame: Self.frame(stale: true, entities: Self.parts()))!, last: &last)
        XCTAssertEqual(stale, [.state(.connecting)])
        let quiet = CoreEntities.updates(CoreEntities(frame: Self.frame(stale: true, entities: Self.parts()))!, last: &last)
        XCTAssertTrue(quiet.isEmpty)
        let back = CoreEntities.updates(CoreEntities(frame: Self.frame(full: true, entities: Self.parts(full: true)))!, last: &last)
        XCTAssertEqual(back.first, .state(.live))
        if case .entities(let e)? = back.last { XCTAssertTrue(e.full) } else { XCTFail("full entities") }
    }

    @MainActor
    func testStoreAppliesEntitiesFromTheSource() async {
        let full = CoreEntities(frame: Self.frame(full: true, order: ["t1"], entities: Self.parts(full: true, terminals: [Self.t1])))!
        let source = ScriptedSource(updates: [.state(.live), .entities(full)])
        let store = MonitorStore(source: source)
        store.start()
        for _ in 0..<100 where store.state.terminals.isEmpty || source.sent.withLock({ $0.isEmpty }) {
            try? await Task.sleep(for: .milliseconds(20))
        }
        XCTAssertEqual(store.state.terminalOrder, ["t1"])
        XCTAssertFalse(store.isStale)
        XCTAssertEqual(source.sent.withLock { $0 }.first, ClientCommand.toolSpans(terminalId: nil).json)
    }
}

final class ScriptedSource: SessionSource, @unchecked Sendable {
    let label = "scripted"
    let script: [SourceUpdate]
    let sent = Mutex<[String]>([])

    init(updates: [SourceUpdate]) {
        script = updates
    }

    func updates() -> AsyncStream<SourceUpdate> {
        let script = script
        return AsyncStream { cont in
            for u in script { cont.yield(u) }
        }
    }

    func send(_ text: String) async {
        sent.withLock { $0.append(text) }
    }
}
