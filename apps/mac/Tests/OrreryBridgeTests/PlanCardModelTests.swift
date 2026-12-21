import XCTest
@testable import OrreryBridge

final class PlanCardModelTests: XCTestCase {
    func dto(_ statuses: [String], done: UInt32? = nil, total: UInt32? = nil, recap: String? = nil, sub: UInt32 = 0, source: String = "todo") -> PlanCardDTO {
        let items = statuses.enumerated().map { PlanStepDTO(text: "step \($0.offset)", status: $0.element) }
        let d = done ?? UInt32(statuses.filter { $0 == "done" }.count)
        return PlanCardDTO(items: items, done: d, total: total ?? UInt32(statuses.count), source: source, recap: recap, subagentsRunning: sub)
    }

    func testProgressLabelAndFraction() throws {
        let m = try XCTUnwrap(PlanCardModel.from(dto(["done", "done", "done", "active", "pending", "pending"]), id: "p1"))
        XCTAssertEqual(m.progress.label, "3/6")
        XCTAssertEqual(m.progress.fraction, 0.5, accuracy: 0.001)
        XCTAssertFalse(m.isComplete)
        XCTAssertEqual(m.activeIndex, 3)
        XCTAssertEqual(m.steps.map(\.status), [.done, .done, .done, .active, .pending, .pending])
    }

    func testCompleteAndClamp() throws {
        let m = try XCTUnwrap(PlanCardModel.from(dto(["done", "done"], done: 9, total: 2), id: "p"))
        XCTAssertEqual(m.progress.done, 2)
        XCTAssertTrue(m.isComplete)
    }

    func testEmptyItemsGiveNoCard() {
        XCTAssertNil(PlanCardModel.from(dto([]), id: "p"))
    }

    func testUnknownStatusAndSourceFallBack() throws {
        let m = try XCTUnwrap(PlanCardModel.from(dto(["weird"], source: "zzz"), id: "p"))
        XCTAssertEqual(m.steps[0].status, .pending)
        XCTAssertEqual(m.source, .desktop)
        XCTAssertEqual(PlanCardModel.from(dto(["done"], source: "desktop"), id: "p")?.source, .desktop)
    }

    func testCutsStepsAndText() throws {
        let many = Array(repeating: "pending", count: 40)
        var d = dto(many)
        d.items[0].text = String(repeating: "x", count: 400)
        let m = try XCTUnwrap(PlanCardModel.from(d, id: "p"))
        XCTAssertEqual(m.steps.count, PlanCardModel.maxSteps)
        XCTAssertEqual(m.steps[0].text.count, PlanCardModel.maxStepChars)
        XCTAssertEqual(m.progress.total, 40)
    }

    func testRecapTrimmedCutAndEmptyDropped() throws {
        let long = String(repeating: "r", count: 500)
        XCTAssertEqual(PlanCardModel.from(dto(["done"], recap: long), id: "p")?.recap?.count, PlanCardModel.maxRecapChars)
        XCTAssertNil(PlanCardModel.from(dto(["done"], recap: "  \n"), id: "p")?.recap)
        XCTAssertEqual(PlanCardModel.from(dto(["done"], recap: " ok "), id: "p")?.recap, "ok")
    }

    func testStaleHidesSubagentsAndKeepsProgress() throws {
        let live = try XCTUnwrap(PlanCardModel.from(dto(["done", "active", "pending"], sub: 2), id: "p"))
        XCTAssertEqual(live.subagentsLine(at: 1), 2)
        XCTAssertNil(live.subagentsLine(at: 0))
        XCTAssertNil(live.subagentsLine(at: 2))
        let stale = live.markedStale(true)
        XCTAssertTrue(stale.stale)
        XCTAssertNil(stale.subagentsLine(at: 1))
        XCTAssertEqual(stale.progress.label, "1/3")
        XCTAssertEqual(PlanCardModel.from(dto(["active"], sub: 0), id: "p")?.subagentsLine(at: 0), nil)
    }

    func testChangedFilesCollapseAndTotals() throws {
        let files = (0..<5).map { ChangedFileDTO(path: "a/f\($0).swift", status: $0 == 4 ? "D" : "M", added: 10, removed: 2) }
        let m = try XCTUnwrap(ChangedFilesModel.from(files, id: "t1"))
        XCTAssertEqual(m.count, 5)
        XCTAssertEqual(m.added, 50)
        XCTAssertEqual(m.removed, 10)
        XCTAssertEqual(m.visible(expanded: false).count, 3)
        XCTAssertEqual(m.visible(expanded: true).count, 5)
        XCTAssertEqual(m.hiddenCount, 2)
        XCTAssertTrue(m.approx)
        XCTAssertEqual(m.files[4].status, .deleted)
        XCTAssertEqual(m.files[0].name, "f0.swift")
        XCTAssertEqual(m.files[0].dir, "a/")
    }

    func testChangedFilesDedupeAndEmpty() {
        XCTAssertNil(ChangedFilesModel.from([], id: "t"))
        let dup = [ChangedFileDTO(path: "x", status: "A", added: 1, removed: 0), ChangedFileDTO(path: "x", status: "M", added: 5, removed: 5)]
        XCTAssertEqual(ChangedFilesModel.from(dup, id: "t")?.count, 1)
        XCTAssertEqual(ChangedFilesModel.from([ChangedFileDTO(path: "x", status: "?", added: 0, removed: 0)], id: "t")?.files[0].status, .modified)
    }

    func testPlanProgressClamps() {
        XCTAssertEqual(PlanProgress(done: -1, total: 4).done, 0)
        XCTAssertEqual(PlanProgress(done: 9, total: 4).done, 4)
        XCTAssertEqual(PlanProgress(done: 0, total: 0).fraction, 0)
        XCTAssertFalse(PlanProgress(done: 0, total: 0).isComplete)
    }

    @MainActor
    func testPlanFocusConsumesOnlyMatchingSession() {
        let focus = PlanFocus()
        let a = SessionRef(id: "a"), b = SessionRef(id: "b")
        focus.ask(a)
        XCTAssertNil(focus.consume(for: b))
        XCTAssertNotNil(focus.request)
        XCTAssertEqual(focus.consume(for: a)?.session, a)
        XCTAssertNil(focus.request)
        focus.ask(a)
        let first = focus.request?.serial
        focus.ask(a)
        XCTAssertNotEqual(first, focus.request?.serial)
    }
}
