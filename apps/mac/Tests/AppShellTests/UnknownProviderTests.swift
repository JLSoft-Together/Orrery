import XCTest
import OrreryBridge
import OrreryUI
import FeatureDisk
import FeatureInbox
import FeatureWorkspace
@testable import Router

@MainActor
final class UnknownProviderTests: XCTestCase {
    private let uuid = "0f8fad5b-d9cb-469f-a165-70867728950e"

    private func terminal(_ provider: Provider, status: SessionStatus = .waiting) -> TerminalSession {
        var t = TerminalSession(id: uuid, title: "t", cwd: "/w", provider: provider, status: status)
        t.processId = 4242
        return t
    }

    private func app(_ t: TerminalSession) -> AppModel {
        let suite = "unknown.provider.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        let store = MonitorStore(source: FixtureSource(), seed: MonitorSnapshot(terminals: [t], agents: []))
        return AppModel(monitor: store, theme: ThemeStore(defaults: d), defaults: d)
    }

    func testUnrecognisedProviderDecodesAsUnknown() throws {
        for raw in ["unknown", "deepseek", "mystery"] {
            XCTAssertEqual(try JSONDecoder().decode(Provider.self, from: Data("\"\(raw)\"".utf8)), .unknown, raw)
        }
        XCTAssertEqual(try JSONDecoder().decode(Provider.self, from: Data("\"codex\"".utf8)), .codex)
    }

    func testUnknownSessionIsNeverResumed() {
        let ref = SessionRef(id: uuid)
        XCTAssertNil(McpWiring.reopen(tab: PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w"), provider: .unknown))
        XCTAssertNil(ResumeProvider.resolve(live: .unknown, model: "claude-opus-4"))
        XCTAssertNil(ResumeProvider.resolve(live: nil, recorded: .unknown, model: "claude-opus-4"))
    }

    func testUnknownSessionGetsNoInputAndNoPlanRequest() {
        let ref = SessionRef(id: uuid)
        let unknown = app(terminal(.unknown))
        XCTAssertFalse(unknown.acceptsInput(ref))
        XCTAssertNil(unknown.inputPid(ref))
        XCTAssertNil(unknown.planRequest(terminal(.unknown), watch: false))
        let claude = app(terminal(.claude))
        XCTAssertEqual(claude.inputPid(ref), 4242)
        XCTAssertNotNil(claude.planRequest(terminal(.claude), watch: false))
    }

    func testUnknownInboxCardOffersNoAnswer() {
        let question = PendingQuestion(id: "q1", sessionId: uuid, kind: .permission, prompt: "p", choices: [AnswerChoice(key: "1", label: "Yes")])
        let info = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)
        func cards(_ provider: Provider) -> [InboxCard] {
            let state = MonitorState(snapshot: MonitorSnapshot(terminals: [terminal(provider)], agents: []))
            return InboxBuilder.build([InboxMachineInput(info: info, state: state, questions: [uuid: question])]).flatMap(\.cards)
        }
        XCTAssertEqual(cards(.unknown).map(\.choices), [[]])
        XCTAssertEqual(cards(.unknown).map(\.canAnswer), [false])
        XCTAssertEqual(cards(.claude).map(\.canAnswer), [true])
    }
}
