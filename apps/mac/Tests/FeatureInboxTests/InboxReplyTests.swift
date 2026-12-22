import XCTest
import OrreryBridge
@testable import FeatureInbox

@MainActor
final class InboxReplyTests: XCTestCase {
    private func open(paneKey: String? = "p1", choices: Bool = false) -> InboxMachineInput {
        var input = InboxTests().inputs()[0]
        let id = input.state.orderedTerminals.first { $0.status == .waiting }!.id
        input.questions = [id: PendingQuestion(id: "q1", sessionId: id, kind: .question, prompt: "Which port?", detail: nil, choices: choices ? [AnswerChoice(key: "1", label: "Yes")] : [])]
        input.core = [id: CoreInboxItem(id: "i1", reason: "question", group: "answer", terminalId: id, paneKey: paneKey, since: nil, stamp: "s1", question: nil, file: nil, peer: nil, note: nil)]
        return input
    }

    private func card(_ m: InboxModel) -> InboxCard {
        m.groups.flatMap(\.cards).first { $0.questionId == "q1" }!
    }

    func testOnlyOpenQuestionsWithAPaneTakeText() {
        let m = InboxModel()
        m.update([open()])
        XCTAssertTrue(card(m).takesText)
        m.update([open(paneKey: nil)])
        XCTAssertFalse(card(m).takesText)
        m.update([open(choices: true)])
        XCTAssertFalse(card(m).takesText)
    }

    func testSendNeedsTextAndSendsOnceTrimmed() async {
        let m = InboxModel()
        m.update([open()])
        var sent: [String] = []
        m.textSender = { _, text in
            sent.append(text)
            return true
        }
        let id = card(m).id
        m.drafts[id] = "   "
        XCTAssertFalse(m.canSendText(id))
        let none = await m.sendDraft(id)
        XCTAssertNil(none)
        m.drafts[id] = " 8080 \n"
        _ = await m.sendDraft(id)
        XCTAssertEqual(sent, ["8080"])
        XCTAssertNil(m.drafts[id])
        m.drafts[id] = "again"
        _ = await m.sendDraft(id)
        XCTAssertEqual(sent, ["8080"])
    }

    func testRefusedKeepsTheDraft() async {
        let m = InboxModel()
        m.update([open()])
        m.textSender = { _, _ in false }
        let id = card(m).id
        m.drafts[id] = "8080"
        let state = await m.sendDraft(id)
        XCTAssertEqual(state, .refused)
        XCTAssertEqual(m.drafts[id], "8080")
    }

    func testLateReplyForAGoneCardLeavesNoState() async {
        let m = InboxModel()
        m.update([open()])
        let id = card(m).id
        m.textSender = { [weak m] _, _ in
            m?.update([])
            return true
        }
        m.drafts[id] = "8080"
        _ = await m.sendDraft(id)
        XCTAssertTrue(m.answers.isEmpty)
        XCTAssertTrue(m.drafts.isEmpty)
    }
}
