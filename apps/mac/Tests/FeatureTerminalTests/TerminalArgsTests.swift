import XCTest
@testable import FeatureTerminal

final class TerminalArgsTests: XCTestCase {
    func testPlainShellHasNoArgs() {
        XCTAssertEqual(TerminalRegistry.args(command: nil, shell: "/bin/zsh"), [])
    }

    func testAgentCommandRunsThenFallsBackToShell() {
        XCTAssertEqual(TerminalRegistry.args(command: "claude", shell: "/bin/zsh"), ["-i", "-c", "claude; exec '/bin/zsh' -l"])
    }

    func testAgentWithModelAndReview() {
        XCTAssertEqual(TerminalRegistry.args(command: "claude --model opus", shell: "/bin/zsh"), ["-i", "-c", "claude --model opus; exec '/bin/zsh' -l"])
        XCTAssertEqual(TerminalRegistry.args(command: "codex review --uncommitted", shell: "/bin/zsh").last, "codex review --uncommitted; exec '/bin/zsh' -l")
        XCTAssertEqual(TerminalRegistry.args(command: "codex `id`", shell: "/bin/zsh"), [])
    }

    func testRejectsUnsafeCommand() {
        XCTAssertEqual(TerminalRegistry.args(command: "claude; rm -rf ~", shell: "/bin/zsh"), [])
    }
}

final class TerminalPasteTests: XCTestCase {
    func testPasteTextNeverEndsWithEnter() {
        XCTAssertEqual(TerminalRegistry.pasteClean("a\r\nb\n\n"), "a\nb")
        XCTAssertEqual(TerminalRegistry.pasteClean("x\u{1b}[201~y\r"), "x[201~y")
    }

    func testDroppedPathsKeepTheGapBeforeTheNextOne() {
        XCTAssertEqual(TerminalRegistry.pasteKeepingGap("/x/a.png "), "/x/a.png ")
        XCTAssertEqual(TerminalRegistry.pasteKeepingGap("ls\n"), "ls")
        XCTAssertEqual(TerminalRegistry.pasteKeepingGap("  "), "")
    }
}
