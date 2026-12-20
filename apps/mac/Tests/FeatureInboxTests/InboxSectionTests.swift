import XCTest
import OrreryBridge
@testable import FeatureInbox

@MainActor
final class InboxSectionTests: XCTestCase {
    func model() -> InboxModel {
        let m = InboxModel()
        m.update(InboxTests().inputs())
        return m
    }

    func testKindRankFitsSortKeyMultiplier() {
        for k in [InboxCardKind.permission, .question, .waiting, .error, .changes] { XCTAssertLessThan(k.rank, 10) }
    }

    func testRestoreOfGoneCardDoesNotSelect() {
        let m = model()
        m.dismiss("ghost")
        m.restore("ghost")
        XCTAssertNil(m.selectedId)
    }

    func testSectionsFollowCoreGroupOrder() {
        let m = model()
        XCTAssertEqual(m.sections.map(\.section), [.answer, .error, .done])
        XCTAssertEqual(m.sections.map(\.count).reduce(0, +), m.total)
        XCTAssertEqual(m.sections.flatMap(\.groups).flatMap(\.cards).map(\.id), m.cardIds)
    }

    func testCoreNoteGroupMovesWaitingCardToNoteSection() {
        var inputs = InboxTests().inputs()
        inputs[0].questions = [:]
        let id = inputs[0].state.orderedTerminals.first { $0.status == .waiting }!.id
        inputs[0].core = [id: CoreInboxItem(id: "i", reason: "note", group: "note", terminalId: id, paneKey: nil, since: nil, stamp: "s", question: nil, file: nil, peer: nil, note: "n")]
        let m = InboxModel()
        m.update(inputs)
        XCTAssertTrue(m.sections.contains { $0.section == .note })
        XCTAssertEqual(m.sections.map(\.section), m.sections.map(\.section).sorted { $0.rank < $1.rank })
    }

    func testRestoreBringsBackDismissedCard() {
        let m = model()
        let before = m.cardIds
        let card = m.groups.flatMap(\.cards).first { InboxKeys.dismissable($0) }!
        m.dismiss(card.id)
        XCTAssertFalse(m.cardIds.contains(card.id))
        m.restore(card.id)
        XCTAssertEqual(m.cardIds, before)
        XCTAssertEqual(m.selectedId, card.id)
    }

    func testRestoreIgnoresUnknownId() {
        let m = model()
        m.restore("nope")
        XCTAssertNil(m.selectedId)
    }
}
