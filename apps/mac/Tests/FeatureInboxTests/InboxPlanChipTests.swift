import XCTest
import OrreryBridge
@testable import FeatureInbox

final class InboxPlanChipTests: XCTestCase {
    func testGroupCarriesPlanProgressForItsTerminal() throws {
        let state = MonitorState(snapshot: SampleData.snapshot())
        let input0 = InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions())
        let ids = InboxBuilder.build([input0]).compactMap { $0.cards.first?.session.id }
        let id = try XCTUnwrap(ids.first)
        let input = InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions(), plans: [id: PlanProgress(done: 3, total: 6)])
        let groups = InboxBuilder.build([input])
        XCTAssertEqual(groups.first { $0.cards.first?.session.id == id }?.plan?.label, "3/6")
        XCTAssertTrue(groups.filter { $0.cards.first?.session.id != id }.allSatisfy { $0.plan == nil })
    }

    func testPlanChangeMakesGroupsDiffer() {
        let state = MonitorState(snapshot: SampleData.snapshot())
        let a = InboxBuilder.build([InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions())])
        let id = a[0].cards[0].session.id
        let b = InboxBuilder.build([InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions(), plans: [id: PlanProgress(done: 1, total: 2, stale: true)])])
        XCTAssertNotEqual(a, b)
    }

    func testOpenPlanActionPassesSession() {
        var got: SessionRef?
        let actions = InboxActions(answer: { _, _ in }, openPane: { _ in }, openPlan: { got = $0 })
        actions.openPlan(SessionRef(id: "s1"))
        XCTAssertEqual(got, SessionRef(id: "s1"))
    }
}

final class InboxPlanChipFixtureTests: XCTestCase {
    static let page = #"{"ok":true,"gen":"g","items":[{"id":"p:2","seq":4,"rev":3,"k":"plan","source":"desktop","done":3,"total":6,"subagents_running":1,"items":[{"text":"a","status":"done"},{"text":"b","status":"done"},{"text":"c","status":"done"},{"text":"d","status":"active"},{"text":"e","status":"pending"},{"text":"f","status":"pending"}]},{"id":"z:9","seq":9,"k":"unknown"}]}"#

    func testChipComesFromCoreJson() throws {
        let json = try JSONDecoder().decode(JSONValue.self, from: Data(Self.page.utf8))
        var log = PlanLog()
        XCTAssertTrue(log.apply(page: json))
        let progress = try XCTUnwrap(log.progress(stale: false))
        let state = MonitorState(snapshot: SampleData.snapshot())
        let id = try XCTUnwrap(InboxBuilder.build([InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions())]).first?.cards.first?.session.id)
        let groups = InboxBuilder.build([InboxMachineInput(info: InboxTests.local, state: state, questions: SampleData.localQuestions(), plans: [id: progress])])
        let chip = try XCTUnwrap(groups.first { $0.cards.first?.session.id == id }?.plan)
        XCTAssertEqual(chip.label, "3/6")
        XCTAssertFalse(chip.stale)
    }

    func testEndedSessionChipIsStale() throws {
        let json = try JSONDecoder().decode(JSONValue.self, from: Data(Self.page.utf8))
        var log = PlanLog()
        _ = log.apply(page: json)
        XCTAssertEqual(log.progress(stale: true)?.stale, true)
    }
}
