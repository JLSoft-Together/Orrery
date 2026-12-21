import XCTest
import OrreryBridge
@testable import FeatureInbox

@MainActor
final class InboxDismissedPruneTests: XCTestCase {
    let t0 = Date(timeIntervalSince1970: 1_800_000_000)

    func model() -> (InboxModel, [InboxMachineInput]) {
        let inputs = InboxTests().inputs()
        let m = InboxModel()
        m.update(inputs, now: t0)
        return (m, inputs)
    }

    func testLiveDismissedIdIsKept() {
        let (m, inputs) = model()
        let id = m.cardIds[0]
        m.dismiss(id, now: t0)
        m.update(inputs, now: t0.addingTimeInterval(InboxModel.dismissedGrace * 3))
        XCTAssertTrue(m.dismissed.contains(id))
        XCTAssertFalse(m.cardIds.contains(id))
    }

    func testGoneIdIsKeptInsideGraceThenPruned() {
        let (m, _) = model()
        let id = m.cardIds[0]
        m.dismiss(id, now: t0)
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace - 1))
        XCTAssertTrue(m.dismissed.contains(id))
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace))
        XCTAssertTrue(m.dismissed.isEmpty)
    }

    func testReturningIdResetsGraceClock() {
        let (m, inputs) = model()
        let id = m.cardIds[0]
        m.dismiss(id, now: t0)
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace - 10))
        m.update(inputs, now: t0.addingTimeInterval(InboxModel.dismissedGrace - 5))
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace + 100))
        XCTAssertTrue(m.dismissed.contains(id))
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace * 2))
        XCTAssertTrue(m.dismissed.isEmpty)
    }

    func testPruneKeepsOnlyGoneIds() {
        let (m, inputs) = model()
        let ids = m.cardIds
        m.dismiss(ids[0], now: t0)
        m.dismiss("gone/id/q/zzz", now: t0)
        m.update(inputs, now: t0.addingTimeInterval(InboxModel.dismissedGrace + 1))
        XCTAssertEqual(m.dismissed, [ids[0]])
    }

    func testPrunedIdCardReappearsWhenItComesBack() {
        let (m, inputs) = model()
        let id = m.cardIds[0]
        m.dismiss(id, now: t0)
        m.update([], now: t0.addingTimeInterval(InboxModel.dismissedGrace + 1))
        m.update(inputs, now: t0.addingTimeInterval(InboxModel.dismissedGrace + 2))
        XCTAssertTrue(m.cardIds.contains(id))
    }
}
