import XCTest
@testable import FeatureTerminal

@MainActor
final class CliChipInsertTests: XCTestCase {
    private func facts(shell: Bool = true, running: Bool = false, atPrompt: Bool = true) -> CommandFacts {
        CommandFacts(shell: shell, live: true, normalBuffer: true, running: running, integrated: true, atPrompt: atPrompt)
    }

    func testAgentPaneIsBlocked() {
        let plan = TerminalRegistry.insertPlan("npm i -g tool", facts: facts(shell: false), bracketed: true)
        XCTAssertEqual(plan.result, .notShell)
        XCTAssertNil(plan.paste)
    }

    func testBusyShellIsBlocked() {
        XCTAssertEqual(TerminalRegistry.insertPlan("npm i -g tool", facts: facts(running: true), bracketed: true).result, .busy)
        let away = TerminalRegistry.insertPlan("npm i -g tool", facts: facts(atPrompt: false), bracketed: false)
        XCTAssertEqual(away.result, .busy)
        XCTAssertNil(away.paste)
    }

    func testIdleShellInsertsTextWithoutNewline() {
        for bracketed in [true, false] {
            let plan = TerminalRegistry.insertPlan("npm i -g tool", facts: facts(), bracketed: bracketed)
            XCTAssertEqual(plan.result, .full)
            let sent = TerminalRegistry.pasteClean(plan.paste ?? "")
            XCTAssertEqual(sent, "npm i -g tool")
            XCTAssertFalse(sent.contains("\n"))
            XCTAssertFalse(sent.contains("\r"))
        }
    }
}
