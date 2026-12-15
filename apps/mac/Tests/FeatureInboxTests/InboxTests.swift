import XCTest
import OrreryBridge
@testable import FeatureInbox

actor CountingSink: AnswerSink {
    private(set) var calls: [String] = []
    let outcome: AnswerOutcome

    init(outcome: AnswerOutcome = .sent) {
        self.outcome = outcome
    }

    func answer(machine: String, session: String, key: String) async -> AnswerOutcome {
        calls.append("\(machine)/\(session)=\(key)")
        return outcome
    }
}

final class InboxTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)

    func inputs(role: PeerRole = .full, reach: MachineReach = .online) -> [InboxMachineInput] {
        var out = [InboxMachineInput(info: Self.local, state: MonitorState(snapshot: SampleData.snapshot()), questions: SampleData.localQuestions())]
        for p in SampleData.peers() {
            var info = p.info
            if info.id == "mac-mini" {
                info.role = role
                info.reach = reach
            }
            out.append(InboxMachineInput(info: info, state: p.state, questions: p.questions))
        }
        return out
    }

    func testBuildsCardsAcrossMachinesInPriorityOrder() {
        let groups = InboxBuilder.build(inputs())
        let kinds = groups.flatMap(\.cards).map(\.kind)
        XCTAssertEqual(kinds, [.question, .permission, .error, .changes])
        XCTAssertEqual(groups.map(\.machine.name), ["mac-mini", "Local Mac", "mac-mini", "mac-mini"])
        let perm = groups[1].cards[0]
        XCTAssertEqual(perm.choices.map(\.label), ["Allow", "Allow and remember", "Deny"])
        XCTAssertEqual(perm.detail, "cargo test --locked -j 4 -p core-vm")
        XCTAssertEqual(groups[3].cards[0].diff, GitDiffStat(files: 4, insertions: 86, deletions: 12))
    }

    func testWaitingWithoutQuestionHasNoChoices() {
        var input = inputs()[0]
        input.questions = [:]
        let card = InboxBuilder.build([input]).first?.cards.first
        XCTAssertEqual(card?.kind, .waiting)
        XCTAssertEqual(card?.message, "permission prompt")
        XCTAssertEqual(card?.choices, [])
    }

    func testCoreQuestionFillsAWaitingCardOnlyWhenTheSessionHasNoText() {
        var input = inputs()[0]
        input.questions = [:]
        let id = input.state.orderedTerminals.first { $0.status == .waiting }!.id
        let hint = CoreInboxItem(id: "i", reason: "ask", group: "g", terminalId: id, paneKey: "p", since: nil, stamp: "s", question: "Overwrite file?", file: nil, peer: nil, note: nil)
        input.core = [id: hint]
        XCTAssertEqual(InboxBuilder.build([input]).first?.cards.first?.message, "permission prompt")
        XCTAssertEqual(InboxBuilder.waitingMessage(nil, core: hint), "Overwrite file?")
        XCTAssertEqual(InboxBuilder.waitingMessage("", core: hint), "Overwrite file?")
        XCTAssertEqual(InboxBuilder.waitingMessage("busy", core: hint), "busy")
        XCTAssertNil(InboxBuilder.waitingMessage(nil, core: nil))
    }

    func testRoleGatesAnswering() {
        let view = InboxBuilder.build(inputs(role: .view)).flatMap(\.cards).first { $0.session.machine == "mac-mini" && $0.kind == .question }
        XCTAssertEqual(view?.canAnswer, false)
        let chat = InboxBuilder.build(inputs(role: .chat)).flatMap(\.cards).first { $0.kind == .question }
        XCTAssertEqual(chat?.canAnswer, true)
        XCTAssertEqual(chat?.canOpenPane, false)
        let stale = InboxBuilder.build(inputs(reach: .stale)).flatMap(\.cards).first { $0.kind == .question }
        XCTAssertEqual(stale?.canAnswer, false)
    }

    @MainActor
    func testNeverAnswersWithoutOwnerClick() async {
        let sink = CountingSink()
        let m = InboxModel()
        for _ in 0..<5 { m.update(inputs()) }
        m.machineFilter = "mac-mini"
        m.dismiss(m.groups.last!.cards[0].id)
        let calls = await sink.calls
        XCTAssertEqual(calls, [])
        XCTAssertEqual(m.answers, [:])
    }

    @MainActor
    func testOwnerClickSendsOnceAndOnlyForListedChoice() async {
        let sink = CountingSink()
        let m = InboxModel()
        m.update(inputs())
        let card = m.groups[0].cards[0]
        let bogus = AnswerChoice(key: "9", label: "rm -rf")
        let refusedBogus = await m.answer(cardId: card.id, choice: bogus, sink: sink)
        XCTAssertNil(refusedBogus)
        let first = await m.answer(cardId: card.id, choice: card.choices[0], sink: sink)
        XCTAssertEqual(first, .sent("4096"))
        let again = await m.answer(cardId: card.id, choice: card.choices[1], sink: sink)
        XCTAssertNil(again)
        let calls = await sink.calls
        XCTAssertEqual(calls, ["mac-mini/r4=1"])
        XCTAssertFalse(m.canSend(card))
    }

    @MainActor
    func testRefusesWhenRoleViewOrQuestionGone() async {
        let sink = CountingSink()
        let m = InboxModel()
        m.update(inputs(role: .view))
        let card = m.groups.flatMap(\.cards).first { $0.kind == .question }!
        let r = await m.answer(cardId: card.id, choice: card.choices[0], sink: sink)
        XCTAssertNil(r)
        m.update(inputs())
        let live = m.groups[0].cards[0]
        m.update(Array(inputs().prefix(1)))
        let gone = await m.answer(cardId: live.id, choice: live.choices[0], sink: sink)
        XCTAssertNil(gone)
        let calls = await sink.calls
        XCTAssertEqual(calls, [])
    }

    @MainActor
    func testUnavailableSinkAllowsRetryAndShowsState() async {
        let m = InboxModel()
        m.update(inputs())
        let card = m.groups[0].cards[0]
        let r = await m.answer(cardId: card.id, choice: card.choices[0], sink: UnavailableAnswerSink())
        XCTAssertEqual(r, .unavailable)
        XCTAssertTrue(m.canSend(card))
    }

    @MainActor
    func testDismissAndFilters() {
        let m = InboxModel()
        m.update(inputs())
        XCTAssertEqual(m.total, 4)
        XCTAssertEqual(m.waitingCount, 2)
        XCTAssertEqual(m.filters.map(\.name), ["mac-mini", "Local Mac"])
        XCTAssertEqual(m.filters.map(\.count), [3, 1])
        m.machineFilter = MachineInfo.localId
        XCTAssertEqual(m.shown.count, 1)
        let changes = m.groups.flatMap(\.cards).first { $0.kind == .changes }!
        m.dismiss(changes.id)
        m.update(inputs())
        XCTAssertEqual(m.total, 3)
    }
}
