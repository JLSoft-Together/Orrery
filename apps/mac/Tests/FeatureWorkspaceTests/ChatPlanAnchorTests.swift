import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class ChatPlanAnchorTests: XCTestCase {
    static let page = #"{"ok":true,"gen":"g","items":[{"id":"u:1","seq":1,"k":"me","at":1000000},{"id":"p:1","seq":3,"k":"plan","at":1150000,"source":"todo","done":1,"total":2,"subagents_running":0,"items":[{"text":"A","status":"done"},{"text":"B","status":"active"}]},{"id":"f:1","seq":2,"k":"files","at":1160000,"files":[{"path":"/p/x.swift","add":2,"del":1}]},{"id":"u:2","seq":50,"k":"me","at":1300000},{"id":"p:4","seq":6,"k":"plan","at":1350000,"source":"todo","done":0,"total":1,"subagents_running":0,"items":[{"text":"C","status":"active"}]},{"id":"f:4","seq":5,"k":"files","at":1360000,"files":[{"path":"/p/y.swift","add":1}]}]}"#

    func events() -> [ActivityEvent] {
        [("e1", 1000), ("e2", 1100), ("e3", 1200), ("e4", 1250), ("e5", 1310), ("e6", 1400)].map {
            ActivityEvent(id: $0.0, at: SampleData.iso(-Double($0.1), now: Date(timeIntervalSince1970: 0)), kind: "tool.started", terminalId: "t", data: ActivityData(tool: "Edit", path: "f\($0.1)"))
        }
    }

    func turns() throws -> [PlanTurn] {
        let json = try JSONDecoder().decode(JSONValue.self, from: Data(Self.page.utf8))
        var log = PlanLog()
        XCTAssertTrue(log.apply(page: json))
        return log.turns()
    }

    func testAnchorsEachTurnBeforeNextPromptAndAppendsLast() throws {
        let t = try turns()
        let base = ChatTimeline.build(session: nil, agents: [], activity: events())
        let cards = ChatTurnCards.make(t, activity: events(), base: base)
        XCTAssertEqual(cards.map(\.anchor), ["e4", nil])
        let out = ChatTimeline.inserting(cards, into: base)
        XCTAssertEqual(out.map(\.id), ["e1", "e2", "e3", "e4", "plan:1", "files:1", "e5", "e6", "plan:4", "files:4"])
    }

    func testSameAnchorKeepsTurnOrder() {
        let plan = PlanCardModel.from(PlanCardDTO(items: [PlanStepDTO(text: "a", status: "active")], done: 0, total: 1, source: "todo"), id: "x")!
        let plan2 = PlanCardModel.from(PlanCardDTO(items: [PlanStepDTO(text: "b", status: "active")], done: 0, total: 1, source: "todo"), id: "y")!
        let base = [ChatItem(id: "a", kind: .prompt("p")), ChatItem(id: "b", kind: .prompt("q"))]
        let out = ChatTimeline.inserting([ChatTurnCards(anchor: "a", plan: plan), ChatTurnCards(anchor: "a", plan: plan2)], into: base)
        XCTAssertEqual(out.map(\.id), ["a", "plan:x", "plan:y", "b"])
    }

    func testNoTurnsLeavesTimelineUntouched() {
        let base = ChatTimeline.build(session: nil, agents: [], activity: events())
        XCTAssertEqual(ChatTurnCards.make([], activity: events(), base: base), [])
    }
}
