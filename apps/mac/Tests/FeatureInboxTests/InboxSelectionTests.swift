import XCTest
import OrreryBridge
@testable import FeatureInbox

@MainActor
final class InboxSelectionTests: XCTestCase {
    func model() -> InboxModel {
        let m = InboxModel()
        m.update(InboxTests().inputs())
        return m
    }

    func testMoveStartsAtEdgesAndClamps() {
        let m = model()
        let ids = m.cardIds
        m.move(1)
        XCTAssertEqual(m.selectedId, ids.first)
        m.move(-1)
        XCTAssertEqual(m.selectedId, ids.first)
        for _ in 0..<10 { m.move(1) }
        XCTAssertEqual(m.selectedId, ids.last)
        let fresh = model()
        fresh.move(-1)
        XCTAssertEqual(fresh.selectedId, ids.last)
    }

    func testDismissMovesSelectionToNeighbour() {
        let m = model()
        let changes = m.groups.flatMap(\.cards).first { $0.kind == .changes }!
        m.select(changes.id)
        m.dismiss(changes.id)
        XCTAssertNotEqual(m.selectedId, changes.id)
        XCTAssertEqual(m.selectedId, m.cardIds.last)
    }

    func testSelectionClearsWhenCardGoes() {
        let m = model()
        m.select(m.cardIds[0])
        m.update([])
        XCTAssertNil(m.selectedId)
    }

    func testNextAnswerableCyclesQuestionsAndPermissions() {
        let m = model()
        let asks = m.groups.flatMap(\.cards).filter { $0.kind == .question || $0.kind == .permission }
        XCTAssertEqual(asks.count, 2)
        XCTAssertEqual(m.nextAnswerable(after: nil)?.id, asks[0].id)
        XCTAssertEqual(m.nextAnswerable(after: asks[0].id)?.id, asks[1].id)
        XCTAssertEqual(m.nextAnswerable(after: asks[1].id)?.id, asks[0].id)
    }

    func testOnlyErrorChangesWaitingAreDismissable() {
        let m = model()
        for c in m.groups.flatMap(\.cards) {
            XCTAssertEqual(InboxKeys.dismissable(c), c.kind != .permission && c.kind != .question)
        }
    }
}
