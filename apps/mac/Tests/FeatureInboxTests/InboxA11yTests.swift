import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureInbox

final class InboxA11yTests: XCTestCase {
    private var groups: [InboxGroup] {
        let tests = InboxTests()
        return InboxBuilder.build(tests.inputs())
    }

    func testCardLabelStartsWithStatusWordThenKind() {
        for card in groups.flatMap(\.cards) {
            let label = InboxA11y.cardLabel(card)
            XCTAssertTrue(label.contains(L.s("inbox.kind.\(card.kind.rawValue)")))
            if let tone = A11yText.tone(.status(card.status)) { XCTAssertTrue(label.hasPrefix(tone)) }
            if let m = card.message, !m.isEmpty { XCTAssertTrue(label.contains(m)) }
        }
    }

    func testChangesCardSpeaksDiffSummary() {
        let card = groups.flatMap(\.cards).first { $0.kind == .changes }
        XCTAssertNotNil(card)
        XCTAssertTrue(InboxA11y.cardLabel(card!).contains(L.f("inbox.diff", 4, 86, 12)))
    }

    func testGroupLabelHasMachineProjectAndSession() {
        let g = groups[0]
        let label = InboxA11y.groupLabel(g)
        XCTAssertTrue(label.contains(g.machine.name))
        XCTAssertTrue(label.contains(g.sessionTitle))
    }
}
