import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class ChatPlanCardTests: XCTestCase {
    func plan(_ id: String) -> PlanCardModel {
        PlanCardModel.from(PlanCardDTO(items: [PlanStepDTO(text: "a", status: "active")], done: 0, total: 1, source: "todo"), id: id)!
    }

    func files(_ id: String) -> ChangedFilesModel {
        ChangedFilesModel.from([ChangedFileDTO(path: "f.swift", status: "M", added: 1, removed: 0)], id: id)!
    }

    func base() -> [ChatItem] {
        [ChatItem(id: "e1", kind: .prompt("hi")), ChatItem(id: "e2", kind: .tool(name: "Edit", detail: nil, failed: false)), ChatItem(id: "e3", kind: .note("turn.completed")), ChatItem(id: "e4", kind: .prompt("next"))]
    }

    func testInsertsAfterAnchorPlanThenFiles() {
        let out = ChatTimeline.inserting([ChatTurnCards(anchor: "e3", plan: plan("t1"), files: files("t1"))], into: base())
        XCTAssertEqual(out.map(\.id), ["e1", "e2", "e3", "plan:t1", "files:t1", "e4"])
    }

    func testEveryTurnWithPlanGetsCard() {
        let turns = [ChatTurnCards(anchor: "e1", plan: plan("t1")), ChatTurnCards(anchor: "e3", plan: plan("t2"))]
        let out = ChatTimeline.inserting(turns, into: base())
        XCTAssertEqual(out.map(\.id), ["e1", "plan:t1", "e2", "e3", "plan:t2", "e4"])
        XCTAssertEqual(ChatTimeline.lastPlanItemId(in: out), "plan:t2")
    }

    func testMissingAnchorAppendsBeforeNeedsYou() {
        var items = base()
        items.append(ChatItem(id: "needs", kind: .needsYou("p")))
        let out = ChatTimeline.inserting([ChatTurnCards(anchor: nil, plan: plan("t1"))], into: items)
        XCTAssertEqual(out.map(\.id).suffix(2), ["plan:t1", "needs"])
    }

    func testFilesOnlyAndEmptyTurn() {
        let out = ChatTimeline.inserting([ChatTurnCards(anchor: "e2", files: files("t1")), ChatTurnCards(anchor: "e1")], into: base())
        XCTAssertEqual(out.map(\.id), ["e1", "e2", "files:t1", "e3", "e4"])
        XCTAssertNil(ChatTimeline.lastPlanItemId(in: out))
    }

    func testNoTurnsKeepsItems() {
        XCTAssertEqual(ChatTimeline.inserting([], into: base()), base())
        XCTAssertEqual(ChatTimeline.build(session: nil, agents: [], activity: [], turns: []), [])
    }
}
